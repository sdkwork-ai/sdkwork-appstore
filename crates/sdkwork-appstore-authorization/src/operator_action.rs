//! Operator action ledger primitives shared by every backend-admin write.
//!
//! Commercial store operations must leave a durable "who did what, to which
//! target, and why" trail. Each backend-admin mutation that changes store state
//! records one [`OperatorAction`] in the same transaction as the state change,
//! so the ledger cannot drift from the state it describes.
//!
//! The ledger is append-only: there is deliberately no update or delete path.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Canonical action codes.
///
/// Each code is the operation id of the write that produced the row, so an audit
/// row can always be traced back to the contract operation that authored it.
pub mod action_code {
    /// Listing lifecycle transition (active, suspended, delisted).
    pub const LISTING_STATUS_UPDATE: &str = "appstore.listings.admin.status.update";
    /// Storefront visibility transition (visible, hidden, featured).
    pub const LISTING_VISIBILITY_UPDATE: &str = "appstore.listings.admin.visibility.update";
    /// Retire a published release version.
    pub const RELEASE_RETIRE: &str = "appstore.releases.retire";
    /// Create, pause, resume, or complete a staged rollout.
    pub const RELEASE_ROLLOUT_UPDATE: &str = "appstore.releases.rollout.update";
    /// Revoke a minted download grant.
    pub const DOWNLOAD_GRANT_REVOKE: &str = "appstore.downloadGrants.revoke";
}

/// Canonical target types referenced by an operator action.
pub mod target_type {
    /// A storefront listing (application) aggregate.
    pub const LISTING: &str = "listing";
    /// A release (version) aggregate.
    pub const RELEASE: &str = "release";
    /// A download grant.
    pub const DOWNLOAD_GRANT: &str = "download_grant";
}

/// One append-only operator action row.
///
/// `reason_code` is a stable machine-readable code (for example
/// `policy_violation`); `reason_detail` is the operator's free-text note. Both
/// are optional because a routine action (resuming a rollout) needs no reason,
/// while a takedown is required to carry one at the API boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperatorAction {
    pub id: String,
    pub action_no: String,
    pub action_code: String,
    pub target_type: String,
    pub target_id: String,
    pub actor_id: String,
    pub actor_type: String,
    pub reason_code: Option<String>,
    pub reason_detail: Option<String>,
    pub payload_snapshot_json: String,
    pub trace_id: Option<String>,
    pub request_id: Option<String>,
    pub occurred_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

/// Inputs an owning service supplies when it records an operator action.
#[derive(Debug, Clone)]
pub struct OperatorActionDraft {
    pub action_code: String,
    pub target_type: String,
    pub target_id: String,
    pub actor_id: String,
    pub reason_code: Option<String>,
    pub reason_detail: Option<String>,
    pub payload_snapshot_json: String,
    pub trace_id: Option<String>,
    pub request_id: Option<String>,
}

impl OperatorActionDraft {
    /// Build a draft for one target; the payload defaults to an empty object.
    #[must_use]
    pub fn new(
        action_code: impl Into<String>,
        target_type: impl Into<String>,
        target_id: impl Into<String>,
        actor_id: impl Into<String>,
    ) -> Self {
        Self {
            action_code: action_code.into(),
            target_type: target_type.into(),
            target_id: target_id.into(),
            actor_id: actor_id.into(),
            reason_code: None,
            reason_detail: None,
            payload_snapshot_json: "{}".to_string(),
            trace_id: None,
            request_id: None,
        }
    }

    /// Attach the operator-supplied reason.
    #[must_use]
    pub fn with_reason(
        mut self,
        reason_code: Option<String>,
        reason_detail: Option<String>,
    ) -> Self {
        self.reason_code = reason_code.and_then(|code| non_empty(code));
        self.reason_detail = reason_detail.and_then(|detail| non_empty(detail));
        self
    }

    /// Attach request correlation facts from the ambient request context.
    #[must_use]
    pub fn with_correlation(
        mut self,
        trace_id: Option<String>,
        request_id: Option<String>,
    ) -> Self {
        self.trace_id = trace_id.and_then(|value| non_empty(value));
        self.request_id = request_id.and_then(|value| non_empty(value));
        self
    }

    /// Attach an operation-specific payload snapshot (already serialized JSON).
    #[must_use]
    pub fn with_payload(mut self, payload_snapshot_json: impl Into<String>) -> Self {
        let payload = payload_snapshot_json.into();
        self.payload_snapshot_json = if payload.trim().is_empty() {
            "{}".to_string()
        } else {
            payload
        };
        self
    }

    /// Stamp the draft into an immutable ledger row.
    #[must_use]
    pub fn into_action(self, now: DateTime<Utc>) -> OperatorAction {
        let id = Uuid::new_v4().to_string();
        let action_no = format!(
            "OPA-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        );
        OperatorAction {
            id,
            action_no,
            action_code: self.action_code,
            target_type: self.target_type,
            target_id: self.target_id,
            actor_id: self.actor_id,
            actor_type: "operator".to_string(),
            reason_code: self.reason_code,
            reason_detail: self.reason_detail,
            payload_snapshot_json: self.payload_snapshot_json,
            trace_id: self.trace_id,
            request_id: self.request_id,
            occurred_at: now,
            created_at: now,
        }
    }
}

fn non_empty(value: String) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draft_trims_blank_reason_and_correlation() {
        let action = OperatorActionDraft::new(
            action_code::LISTING_STATUS_UPDATE,
            target_type::LISTING,
            "listing-1",
            "operator-1",
        )
        .with_reason(Some("  ".to_string()), Some("  policy ".to_string()))
        .with_correlation(Some(" ".to_string()), None)
        .into_action(Utc::now());

        assert_eq!(action.reason_code, None);
        assert_eq!(action.reason_detail.as_deref(), Some("policy"));
        assert_eq!(action.trace_id, None);
        assert_eq!(action.actor_type, "operator");
        assert!(action.action_no.starts_with("OPA-"));
    }

    #[test]
    fn draft_defaults_payload_to_empty_object() {
        let action = OperatorActionDraft::new(
            action_code::RELEASE_RETIRE,
            target_type::RELEASE,
            "release-1",
            "operator-1",
        )
        .with_payload("   ")
        .into_action(Utc::now());

        assert_eq!(action.payload_snapshot_json, "{}");
    }
}
