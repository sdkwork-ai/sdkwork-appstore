-- sdkwork:migration
-- id: 0014_appstore_listing_role_visibility
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Add IAM role visibility to the App Store listing catalog.
--
--   The catalog keeps a per-tenant restriction switch, one canonical grant row
--   per (listing, role_code), and a denormalized `role_restricted` flag on the
--   listing used by the consumer visibility predicate. Tenant and listing ids
--   are TEXT in this module; only the optimistic-concurrency version is BIGINT.
-- reversible: true
-- rollback: down-migration (drops the policy and grant tables, and the
--   denormalized flag; role assignments are lost and must be restored from a
--   backup taken before the down migration)
-- transactional: true
-- lock: lightweight on appstore_application_listing (AddColumn only; no rewrite)
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

CREATE TABLE IF NOT EXISTS appstore_listing_visibility_policy (
  tenant_id TEXT PRIMARY KEY,
  role_restriction_enabled BOOLEAN NOT NULL DEFAULT FALSE,
  version BIGINT NOT NULL DEFAULT 1,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_by TEXT NOT NULL DEFAULT '0',
  CONSTRAINT ck_appstore_listing_visibility_policy_version CHECK (version > 0)
);

CREATE TABLE IF NOT EXISTS appstore_listing_visibility_grant (
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  role_code VARCHAR(128) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, listing_id, role_code),
  CONSTRAINT ck_appstore_listing_visibility_grant_role_code
    CHECK (role_code ~ '^[a-z][a-z0-9_.-]{0,127}$')
);

CREATE INDEX IF NOT EXISTS idx_appstore_listing_visibility_grant_role
  ON appstore_listing_visibility_grant (tenant_id, role_code, listing_id);

ALTER TABLE appstore_application_listing
  ADD COLUMN IF NOT EXISTS role_restricted BOOLEAN NOT NULL DEFAULT FALSE;

COMMIT;
