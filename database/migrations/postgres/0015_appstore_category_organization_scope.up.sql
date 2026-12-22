-- sdkwork:migration
-- id: 0015_appstore_category_organization_scope
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Partition App Store catalog categories and their localizations by organization.
--
--   Existing rows take the tenant-global sentinel `0`, preserving the previous
--   storefront taxonomy for TENANT logins and public reads. An ORGANIZATION
--   login reads and writes only its own positive organization lane.
-- reversible: true
-- rollback: down-migration (drops the organization columns and restores the
--   previous tenant-only unique keys; deployments that reused one code in
--   multiple organizations must resolve duplicates from a backup first)
-- transactional: true
-- lock: lightweight on appstore_category/appstore_category_localization
--   (AddColumn with default; constraint rebuild scans both small tables)
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE appstore_category
  ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
ALTER TABLE appstore_category
  DROP CONSTRAINT IF EXISTS appstore_category_tenant_id_category_code_key;
ALTER TABLE appstore_category
  DROP CONSTRAINT IF EXISTS appstore_category_tenant_organization_code_key;
ALTER TABLE appstore_category
  ADD CONSTRAINT appstore_category_tenant_organization_code_key
  UNIQUE (tenant_id, organization_id, category_code);

ALTER TABLE appstore_category_localization
  ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
ALTER TABLE appstore_category_localization
  DROP CONSTRAINT IF EXISTS appstore_category_localization_tenant_id_category_id_locale_key;
ALTER TABLE appstore_category_localization
  DROP CONSTRAINT IF EXISTS appstore_category_localization_tenant_organization_category_locale_key;
ALTER TABLE appstore_category_localization
  ADD CONSTRAINT appstore_category_localization_tenant_organization_category_locale_key
  UNIQUE (tenant_id, organization_id, category_id, locale);

COMMIT;
