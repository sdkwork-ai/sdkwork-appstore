//! Role visibility for the App Store listing catalog.
//!
//! The tenant policy is the switch; grants narrow one listing to the listed
//! IAM roles. Tenant, listing and admin ids are TEXT in this module. The
//! policy version is a 64-bit optimistic-concurrency token and crosses the
//! JSON wire boundary as a decimal string.

use serde::{Deserialize, Serialize};

use crate::error::{AppstoreServiceError, AppstoreServiceResult};

/// Maximum number of distinct canonical role codes one listing may grant.
pub const MAX_LISTING_VISIBILITY_ROLE_GRANTS: usize = 64;
/// Maximum accepted length of one IAM role code (matches the DB check).
pub const LISTING_ROLE_CODE_MAX_LEN: usize = 128;

/// One tenant's role-restriction switch for the listing catalog.
///
/// A tenant without a stored policy row is reported as `false` / version 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingVisibilityPolicy {
    pub role_restriction_enabled: bool,
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub version: i64,
    /// RFC 3339 timestamp of the last change; empty before the first change.
    pub updated_at: String,
    /// Admin subject id of the last change; `"0"` before the first change.
    pub updated_by: String,
}

impl Default for ListingVisibilityPolicy {
    fn default() -> Self {
        Self {
            role_restriction_enabled: false,
            version: 1,
            updated_at: String::new(),
            updated_by: "0".to_string(),
        }
    }
}

/// Canonical grant list plus the listing version after the replacement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListingRoleGrants {
    pub listing_id: String,
    pub allowed_role_codes: Vec<String>,
    pub version: i32,
}

/// Trim → lowercase → de-duplicate → sort, validating the IAM role alphabet.
///
/// An empty input array is the canonical "open to every role" representation.
/// Blank entries are rejected rather than silently dropped so a typo cannot
/// turn into an accidental grant removal.
pub fn normalize_listing_role_codes(values: &[String]) -> AppstoreServiceResult<Vec<String>> {
    let mut normalized = Vec::with_capacity(values.len());
    for raw in values {
        let code = raw.trim().to_ascii_lowercase();
        if !role_code_is_valid(&code) {
            return Err(AppstoreServiceError::ValidationFailed(format!(
                "Invalid IAM role code: {raw}"
            )));
        }
        normalized.push(code);
    }
    normalized.sort();
    normalized.dedup();
    if normalized.len() > MAX_LISTING_VISIBILITY_ROLE_GRANTS {
        return Err(AppstoreServiceError::ValidationFailed(format!(
            "allowedRoleCodes cannot contain more than {MAX_LISTING_VISIBILITY_ROLE_GRANTS} entries"
        )));
    }
    Ok(normalized)
}

/// True when `code` is a canonical lowercase IAM role code.
#[must_use]
pub fn role_code_is_valid(code: &str) -> bool {
    if code.is_empty() || code.len() > LISTING_ROLE_CODE_MAX_LEN {
        return false;
    }
    let mut chars = code.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_lowercase()
        && chars.all(|value| {
            value.is_ascii_lowercase() || value.is_ascii_digit() || matches!(value, '_' | '.' | '-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn normalizes_trim_lowercase_sorts_and_dedupes() {
        let normalized = normalize_listing_role_codes(&codes(&[
            " Org_Finance ",
            "org_admin",
            "ORG_FINANCE",
            "org.auditor",
        ]))
        .expect("canonical codes");
        assert_eq!(
            normalized,
            codes(&["org.auditor", "org_admin", "org_finance"])
        );
    }

    #[test]
    fn empty_array_clears_grants() {
        assert!(normalize_listing_role_codes(&[]).unwrap().is_empty());
    }

    #[test]
    fn rejects_blank_and_malformed_role_codes() {
        for invalid in ["", "   ", "org finance", "1org", "org/finance", "组织"] {
            assert!(
                matches!(
                    normalize_listing_role_codes(&codes(&[invalid])),
                    Err(AppstoreServiceError::ValidationFailed(_))
                ),
                "{invalid:?} must be rejected"
            );
        }
    }

    #[test]
    fn enforces_the_64_distinct_role_limit_after_dedupe() {
        let values: Vec<String> = (0..65).map(|index| format!("role_{index}")).collect();
        assert!(matches!(
            normalize_listing_role_codes(&values),
            Err(AppstoreServiceError::ValidationFailed(_))
        ));
        let mut with_duplicates: Vec<String> = values[..64].to_vec();
        with_duplicates.push("ROLE_0".to_string());
        assert_eq!(
            normalize_listing_role_codes(&with_duplicates)
                .expect("duplicates collapse")
                .len(),
            64
        );
    }
}
