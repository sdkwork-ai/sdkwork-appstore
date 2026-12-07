//! Persistence for the append-only operator action ledger.
//!
//! A ledger row is written in the same transaction as the state transition it
//! describes, so an auditor never sees a transition without its actor, and never
//! sees an actor claim for a transition that rolled back.

use crate::executor::AppstoreTransaction;
use crate::pool::AppstoreSqlxDb;
use sdkwork_appstore_authorization::operator_action::OperatorAction;

/// Statement shared by the transactional and standalone writers.
const INSERT_OPERATOR_ACTION_SQL: &str = r#"
INSERT INTO appstore_operator_action (
    id, tenant_id, organization_id, action_no, action_code, target_type, target_id,
    actor_id, actor_type, reason_code, reason_detail, payload_snapshot_json,
    trace_id, request_id, occurred_at, created_at
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

/// Appends one ledger row inside `transaction`.
///
/// The caller owns the transaction boundary: this helper never commits, so a
/// failed state update can still roll the ledger row back with it.
pub(crate) async fn insert_operator_action_tx(
    db: &AppstoreSqlxDb,
    transaction: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    organization_id: &str,
    action: &OperatorAction,
) -> Result<(), String> {
    db.query(INSERT_OPERATOR_ACTION_SQL)
        .bind(action.id.as_str())
        .bind(tenant_id)
        .bind(organization_id)
        .bind(action.action_no.as_str())
        .bind(action.action_code.as_str())
        .bind(action.target_type.as_str())
        .bind(action.target_id.as_str())
        .bind(action.actor_id.as_str())
        .bind(action.actor_type.as_str())
        .bind(action.reason_code.as_deref())
        .bind(action.reason_detail.as_deref())
        .bind(action.payload_snapshot_json.as_str())
        .bind(action.trace_id.as_deref())
        .bind(action.request_id.as_deref())
        .bind(action.occurred_at)
        .bind(action.created_at)
        .execute_tx(transaction)
        .await
        .map(|_| ())
        .map_err(|error| format!("Database error: {error}"))
}
