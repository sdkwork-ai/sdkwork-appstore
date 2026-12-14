-- sdkwork:migration
-- id: 0013_application_download_profile
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Add the operator-owned download profile of one application.
--
--   The storefront download detail page (`/app/{appId}`) presents the
--   application delivery surfaces: the PC desktop build, the H5 build, the
--   mobile-app code, and the mini-program code. The first two resolve from the
--   per-platform release matrix. The two scan targets are operator input: which
--   URL a mobile-app code and a mini-program code point at.
--
--   They used to exist only as seeded `appstore_application_platform.config_json.qrUrl`
--   values, which the platform-delivery seed rebuilds on every apply and which
--   are scoped to a release lane, not to the application. This table owns them
--   as one aggregate per application (UNIQUE (tenant_id, app_id)), so an
--   operator write survives a re-seed and the storefront reads one indexed row.
--
--   No foreign keys are declared: the profile must outlive a catalog change and
--   the only coupling is the application id.
-- reversible: true
-- rollback: down-migration (drops the new table; rows are operator input, so a
--   restore re-creates them from a backup taken before this migration)
-- transactional: true
-- lock: none on existing tables (new table only)
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

CREATE TABLE IF NOT EXISTS appstore_application_download_profile (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_id TEXT NOT NULL,
  mobile_app_qr_url TEXT,
  miniprogram_qr_url TEXT,
  miniprogram_platform_code TEXT,
  updated_by TEXT,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, app_id)
);

COMMIT;
