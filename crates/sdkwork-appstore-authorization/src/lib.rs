//! Shared authorization helpers for App Store domain services.

pub mod operator_action;

pub use operator_action::{action_code, target_type, OperatorAction, OperatorActionDraft};

/// Returns true when `granted` satisfies `required`.
///
/// Grant patterns are evaluated with the canonical SDKWork rules
/// (`PERMISSION_STANDARD_SPEC.md` §Permission Codes, mirrored by
/// `sdkwork_web_core::permission_code_matches`): exact code, global `*`,
/// `{domain}.*`, and `*.{action}`. Comparing codes by string equality alone
/// makes a `*` or `*.read` grant unusable, which is why a platform super-admin
/// and a role holding `appstore.listings.admin` were both refused
/// `appstore.listings.admin.read` with HTTP 403.
pub fn scope_granted(scopes: &[String], required: &str) -> bool {
    scopes
        .iter()
        .any(|granted| permission_code_matches(granted, required))
}

/// Returns true when a single granted permission code authorizes `required`.
pub fn permission_code_matches(granted: &str, required: &str) -> bool {
    let granted = granted.trim().to_ascii_lowercase();
    let required = required.trim().to_ascii_lowercase();
    if granted.is_empty() || required.is_empty() {
        return false;
    }
    if granted == "*" || granted == required {
        return true;
    }
    if let Some(prefix) = granted.strip_suffix(".*") {
        let prefix = prefix.trim_end_matches('.');
        return !prefix.is_empty()
            && (required == prefix || required.starts_with(&format!("{prefix}.")));
    }
    if let Some(action) = granted.strip_prefix("*.") {
        let action = action.trim_start_matches('.');
        return !action.is_empty() && required.split('.').next_back() == Some(action);
    }
    false
}

/// Returns an error message when the required scope is absent.
pub fn missing_scope_message(required: &str) -> String {
    format!("Missing required scope: {required}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(codes: &[&str]) -> Vec<String> {
        codes.iter().map(|code| (*code).to_string()).collect()
    }

    #[test]
    fn exact_scope_matches() {
        let scopes = owned(&["appstore.catalog.admin"]);
        assert!(scope_granted(&scopes, "appstore.catalog.admin"));
    }

    #[test]
    fn wildcard_scope_matches() {
        let scopes = owned(&["appstore.moderation.*"]);
        assert!(scope_granted(&scopes, "appstore.moderation.read"));
        assert!(!scope_granted(&scopes, "appstore.catalog.admin"));
    }

    /// A break-glass or delegated `*` grant authorizes every code; refusing it
    /// is what made the platform super-admin account report "no permission".
    #[test]
    fn global_wildcard_matches_every_scope() {
        let scopes = owned(&["*"]);
        assert!(scope_granted(&scopes, "appstore.listings.admin.read"));
        assert!(scope_granted(&scopes, "appstore.listings.admin"));
    }

    #[test]
    fn action_wildcard_matches_that_action_only() {
        let scopes = owned(&["*.read"]);
        assert!(scope_granted(&scopes, "appstore.listings.admin.read"));
        assert!(!scope_granted(&scopes, "appstore.listings.admin"));
    }

    /// A code that is a string prefix of another code grants nothing: the
    /// missing `.read` suffix is exactly the defect that produced the 403.
    #[test]
    fn a_prefix_of_the_required_code_does_not_grant_it() {
        let scopes = owned(&["appstore.listings.admin"]);
        assert!(!scope_granted(&scopes, "appstore.listings.admin.read"));
        assert!(scope_granted(&scopes, "appstore.listings.admin"));
    }

    #[test]
    fn blank_scope_or_requirement_matches_nothing() {
        assert!(!scope_granted(&owned(&[""]), "appstore.listings.admin"));
        assert!(!scope_granted(&owned(&["*"]), "  "));
        assert!(!scope_granted(&[], "appstore.listings.admin"));
    }

    /// Every permission code the backend services enforce at runtime must exist
    /// in the app-owned IAM catalog, otherwise no role — not even a wildcard
    /// holder — can satisfy it and the surface answers 403 for every caller.
    #[test]
    fn catalog_declares_every_enforced_scope() {
        const CATALOG: &str = include_str!("../../../specs/iam.module.manifest.json");
        let manifest: serde_json::Value =
            serde_json::from_str(CATALOG).expect("appstore iam.module.manifest.json must parse");
        let declared: Vec<String> = manifest["permissions"]["catalog"]
            .as_array()
            .expect("catalog array")
            .iter()
            .filter_map(|entry| entry["code"].as_str().map(str::to_string))
            .collect();
        let operator_role = manifest["roles"]["domainStandardRoles"]
            .as_array()
            .expect("domainStandardRoles array")
            .iter()
            .find(|role| role["code"] == "appstore_admin_operator")
            .expect("appstore_admin_operator role");
        let operator_grants: Vec<String> = operator_role["permissionPatterns"]
            .as_array()
            .expect("permissionPatterns array")
            .iter()
            .filter_map(|pattern| pattern.as_str().map(str::to_string))
            .collect();

        let enforced = [
            // operator reads and writes
            "appstore.listings.admin.read",
            "appstore.listings.admin",
            "appstore.listings.write",
            "appstore.catalog.admin",
            "appstore.publishers.admin",
            "appstore.analytics.operator",
            "appstore.analytics.publisher",
            "appstore.market_channels.read",
            "appstore.market_channels.write",
            "appstore.market_releases.read",
            "appstore.market_releases.sync",
            "appstore.moderation.read",
            "appstore.moderation.assign",
            "appstore.moderation.decide",
            "appstore.moderation.appeal",
        ];
        for code in enforced {
            assert!(
                declared.iter().any(|entry| entry == code),
                "runtime scope {code} is missing from the IAM catalog; no role can hold it"
            );
        }
        for code in ["appstore.listings.admin.read", "appstore.listings.admin"] {
            assert!(
                scope_granted(&operator_grants, code),
                "appstore_admin_operator must be granted {code}"
            );
        }
    }
}
