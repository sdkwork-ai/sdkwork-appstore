-- sdkwork:migration
-- id: 0012_operator_action_audit
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Add the operator action ledger so commercial store operations are auditable.
--
--   Commercial store operations need a durable "who did what, to which target,
--   and why" trail: taking a listing down, suspending a listing, retiring a
--   release, pausing or resuming a staged rollout, and revoking a download
--   grant. The existing tables record the resulting state (listing_status,
--   release_status, grant_status, retired_at, delisted_at) but never the acting
--   operator or the reason, and `appstore_moderation_decision` only covers
--   submission review decisions.
--
--   This table is additive and is the only store that carries operator intent.
--   It is append-only: rows are never updated or deleted, because an audit trail
--   that can be rewritten is not an audit trail.
--
--   No foreign keys are declared on purpose: an audit row must survive deletion
--   of the target it describes.
-- reversible: false
-- rollback: forward-fix (an append-only audit ledger; dropping the table would
--   destroy the operator trail, so a repair is an additive migration)
-- transactional: true
-- lock: none on existing tables (new table only)
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

CREATE TABLE IF NOT EXISTS appstore_operator_action (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  action_no TEXT NOT NULL,
  action_code TEXT NOT NULL,
  target_type TEXT NOT NULL,
  target_id TEXT NOT NULL,
  actor_id TEXT NOT NULL,
  actor_type TEXT NOT NULL DEFAULT 'operator',
  reason_code TEXT,
  reason_detail TEXT,
  payload_snapshot_json TEXT NOT NULL DEFAULT '{}',
  trace_id TEXT,
  request_id TEXT,
  occurred_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, action_no)
);

CREATE INDEX IF NOT EXISTS idx_appstore_operator_action_target
  ON appstore_operator_action (tenant_id, target_type, target_id, occurred_at DESC);

CREATE INDEX IF NOT EXISTS idx_appstore_operator_action_actor
  ON appstore_operator_action (tenant_id, actor_id, occurred_at DESC);

CREATE INDEX IF NOT EXISTS idx_appstore_operator_action_code
  ON appstore_operator_action (tenant_id, action_code, occurred_at DESC);

COMMIT;
