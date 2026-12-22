-- sdkwork:migration
-- id: 0015_appstore_category_organization_scope.down
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Reverse 0015_appstore_category_organization_scope.
--
--   Dropping the organization columns collapses every organization's category
--   codes back onto the old tenant-only unique keys; deployments that reused a
--   code in more than one organization MUST NOT apply this lossy reverse
--   without first resolving those duplicates from a backup.
-- reversible: false
-- rollback: forward-fix (re-apply the up migration after restoring a backup
--   that preserves each organization's category ownership)
-- transactional: true
-- lock: exclusive on appstore_category/appstore_category_localization
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE appstore_category_localization
  DROP CONSTRAINT IF EXISTS appstore_category_localization_tenant_organization_category_locale_key;
ALTER TABLE appstore_category_localization
  DROP COLUMN IF EXISTS organization_id;
ALTER TABLE appstore_category_localization
  ADD CONSTRAINT appstore_category_localization_tenant_id_category_id_locale_key
  UNIQUE (tenant_id, category_id, locale);

ALTER TABLE appstore_category
  DROP CONSTRAINT IF EXISTS appstore_category_tenant_organization_code_key;
ALTER TABLE appstore_category
  DROP COLUMN IF EXISTS organization_id;
ALTER TABLE appstore_category
  ADD CONSTRAINT appstore_category_tenant_id_category_code_key
  UNIQUE (tenant_id, category_code);

COMMIT;
