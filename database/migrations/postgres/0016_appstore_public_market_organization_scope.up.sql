-- sdkwork:migration
-- id: 0016_appstore_public_market_organization_scope
-- engine: postgres
-- module: sdkwork-appstore
-- purpose: Partition App Store publisher listings, applications, releases,
--   release artifacts, catalog collections and featured slots by organization
--   so an organization can own an imported public-market clone without
--   colliding with the tenant-global (`organization_id = 0`) public row.
--   Existing rows keep their current organization scope.
-- reversible: true
-- rollback: down-migration (requires unique tenant/org natural keys first)
-- transactional: true
-- lock: lightweight on the touched tables (AddColumn with default; constraint
--   rebuild scans each table)
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

-- Organization partition for editorial collections, their localizations and
-- items, and featured slots.
ALTER TABLE appstore_catalog_collection
  ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
ALTER TABLE appstore_catalog_collection
  DROP CONSTRAINT IF EXISTS appstore_catalog_collection_tenant_id_collection_code_key;
ALTER TABLE appstore_catalog_collection
  DROP CONSTRAINT IF EXISTS appstore_catalog_collection_tenant_org_code_key;
ALTER TABLE appstore_catalog_collection
  ADD CONSTRAINT appstore_catalog_collection_tenant_org_code_key
  UNIQUE (tenant_id, organization_id, collection_code);

ALTER TABLE appstore_catalog_collection_localization
  ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
ALTER TABLE appstore_catalog_collection_localization
  DROP CONSTRAINT IF EXISTS appstore_catalog_collection_localization_tenant_id_collection_id_locale_key;
ALTER TABLE appstore_catalog_collection_localization
  DROP CONSTRAINT IF EXISTS appstore_catalog_collection_localization_tenant_org_collection_locale_key;
ALTER TABLE appstore_catalog_collection_localization
  ADD CONSTRAINT appstore_catalog_collection_localization_tenant_org_collection_locale_key
  UNIQUE (tenant_id, organization_id, collection_id, locale);

ALTER TABLE appstore_catalog_collection_item
  ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
ALTER TABLE appstore_catalog_collection_item
  DROP CONSTRAINT IF EXISTS appstore_catalog_collection_item_tenant_id_collection_id_listing_id_key;
ALTER TABLE appstore_catalog_collection_item
  DROP CONSTRAINT IF EXISTS appstore_catalog_collection_item_tenant_org_collection_listing_key;
ALTER TABLE appstore_catalog_collection_item
  ADD CONSTRAINT appstore_catalog_collection_item_tenant_org_collection_listing_key
  UNIQUE (tenant_id, organization_id, collection_id, listing_id);

ALTER TABLE appstore_catalog_featured_slot
  ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
ALTER TABLE appstore_catalog_featured_slot
  DROP CONSTRAINT IF EXISTS appstore_catalog_featured_slot_tenant_id_slot_code_starts_at_key;
ALTER TABLE appstore_catalog_featured_slot
  DROP CONSTRAINT IF EXISTS appstore_catalog_featured_slot_tenant_org_slot_starts_key;
ALTER TABLE appstore_catalog_featured_slot
  ADD CONSTRAINT appstore_catalog_featured_slot_tenant_org_slot_starts_key
  UNIQUE (tenant_id, organization_id, slot_code, starts_at);

-- Organization partition for the managed application/listing/release natural
-- keys (both pre-rename and post-rename constraint names are dropped for
-- deployments created before migration 0007).
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_app_tenant_id_app_no_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_app_tenant_id_app_key_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_app_tenant_id_app_slug_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_application_tenant_id_app_no_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_application_tenant_id_app_key_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_application_tenant_id_app_slug_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_application_tenant_org_app_no_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_application_tenant_org_app_key_key;
ALTER TABLE appstore_application
  DROP CONSTRAINT IF EXISTS appstore_application_tenant_org_app_slug_key;
ALTER TABLE appstore_application
  ADD CONSTRAINT appstore_application_tenant_org_app_no_key
  UNIQUE (tenant_id, organization_id, app_no);
ALTER TABLE appstore_application
  ADD CONSTRAINT appstore_application_tenant_org_app_key_key
  UNIQUE (tenant_id, organization_id, app_key);
ALTER TABLE appstore_application
  ADD CONSTRAINT appstore_application_tenant_org_app_slug_key
  UNIQUE (tenant_id, organization_id, app_slug);

ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_listing_tenant_id_listing_no_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_listing_tenant_id_app_id_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_listing_tenant_id_listing_slug_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_application_listing_tenant_id_listing_no_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_application_listing_tenant_id_app_id_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_application_listing_tenant_id_listing_slug_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_application_listing_tenant_org_listing_no_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_application_listing_tenant_org_app_id_key;
ALTER TABLE appstore_application_listing
  DROP CONSTRAINT IF EXISTS appstore_application_listing_tenant_org_listing_slug_key;
ALTER TABLE appstore_application_listing
  ADD CONSTRAINT appstore_application_listing_tenant_org_listing_no_key
  UNIQUE (tenant_id, organization_id, listing_no);
ALTER TABLE appstore_application_listing
  ADD CONSTRAINT appstore_application_listing_tenant_org_app_id_key
  UNIQUE (tenant_id, organization_id, app_id);
ALTER TABLE appstore_application_listing
  ADD CONSTRAINT appstore_application_listing_tenant_org_listing_slug_key
  UNIQUE (tenant_id, organization_id, listing_slug);

ALTER TABLE appstore_application_release
  DROP CONSTRAINT IF EXISTS appstore_release_tenant_id_release_no_key;
ALTER TABLE appstore_application_release
  DROP CONSTRAINT IF EXISTS appstore_release_tenant_id_listing_id_channel_id_version_code_key;
ALTER TABLE appstore_application_release
  DROP CONSTRAINT IF EXISTS appstore_application_release_tenant_id_release_no_key;
ALTER TABLE appstore_application_release
  DROP CONSTRAINT IF EXISTS appstore_application_release_tenant_id_listing_id_channel_id_version_code_key;
ALTER TABLE appstore_application_release
  DROP CONSTRAINT IF EXISTS appstore_application_release_tenant_org_release_no_key;
ALTER TABLE appstore_application_release
  DROP CONSTRAINT IF EXISTS appstore_application_release_tenant_org_listing_channel_version_key;
ALTER TABLE appstore_application_release
  ADD CONSTRAINT appstore_application_release_tenant_org_release_no_key
  UNIQUE (tenant_id, organization_id, release_no);
ALTER TABLE appstore_application_release
  ADD CONSTRAINT appstore_application_release_tenant_org_listing_channel_version_key
  UNIQUE (tenant_id, organization_id, listing_id, channel_id, version_code);

ALTER TABLE appstore_application_release_artifact
  DROP CONSTRAINT IF EXISTS appstore_release_artifact_tenant_id_artifact_no_key;
ALTER TABLE appstore_application_release_artifact
  DROP CONSTRAINT IF EXISTS appstore_release_artifact_tenant_id_release_id_platform_architecture_package_format_key;
ALTER TABLE appstore_application_release_artifact
  DROP CONSTRAINT IF EXISTS appstore_application_release_artifact_tenant_id_artifact_no_key;
ALTER TABLE appstore_application_release_artifact
  DROP CONSTRAINT IF EXISTS appstore_application_release_artifact_tenant_id_release_id_platform_architecture_package_format_key;
ALTER TABLE appstore_application_release_artifact
  DROP CONSTRAINT IF EXISTS appstore_application_release_artifact_tenant_org_artifact_no_key;
ALTER TABLE appstore_application_release_artifact
  DROP CONSTRAINT IF EXISTS appstore_application_release_artifact_tenant_org_release_platform_key;
ALTER TABLE appstore_application_release_artifact
  ADD CONSTRAINT appstore_application_release_artifact_tenant_org_artifact_no_key
  UNIQUE (tenant_id, organization_id, artifact_no);
ALTER TABLE appstore_application_release_artifact
  ADD CONSTRAINT appstore_application_release_artifact_tenant_org_release_platform_key
  UNIQUE (tenant_id, organization_id, release_id, platform, architecture, package_format);

COMMIT;
