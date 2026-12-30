# App Store Table Catalog

This document mirrors the current 77-table schema registry and the effective DDL from the
immutable baseline plus ordered migrations so later agents can see every table without
opening raw SQL first. The canonical machine-readable sources are
`docs/schema-registry/tables/001-appstore.yaml`, `database/contract/schema.yaml`, and
`database/ddl/baseline/postgres/0001_appstore_baseline.sql` with
`database/migrations/postgres/`.

## appstore_application

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  publisher_id TEXT NOT NULL,
  app_no TEXT NOT NULL,
  app_key TEXT NOT NULL,
  app_slug TEXT NOT NULL,
  display_name TEXT NOT NULL,
  default_locale TEXT NOT NULL,
  app_type TEXT NOT NULL,
  runtime_family TEXT NOT NULL,
  runtime_framework TEXT NOT NULL,
  app_status TEXT NOT NULL,
  distribution_status TEXT NOT NULL,
  review_status TEXT NOT NULL,
  monetization_mode TEXT NOT NULL,
  primary_category_id TEXT,
  secondary_category_id TEXT,
  age_rating_code TEXT,
  content_rating_json TEXT NOT NULL DEFAULT '{}',
  official_website_url TEXT,
  support_url TEXT,
  privacy_policy_url TEXT,
  terms_url TEXT,
  icon_media_id TEXT,
  icon TEXT NOT NULL DEFAULT '{}',
  icon_resource_snapshot TEXT NOT NULL DEFAULT '',
  resource_list TEXT NOT NULL DEFAULT '[]',
  access_url TEXT,
  config TEXT NOT NULL DEFAULT '{}',
  runtime_status INTEGER NOT NULL DEFAULT 1,
  install_skill TEXT NOT NULL DEFAULT '{}',
  install_config TEXT NOT NULL DEFAULT '{}',
  install_platforms TEXT NOT NULL DEFAULT '[]',
  platforms TEXT NOT NULL DEFAULT '[]',
  release_notes TEXT NOT NULL DEFAULT '[]',
  package_name TEXT,
  bundle_id TEXT,
  store_url TEXT,
  artifact_resource_snapshot TEXT NOT NULL DEFAULT '',
  download_count BIGINT NOT NULL DEFAULT 0,
  rating_avg TEXT NOT NULL DEFAULT '0',
  rating_count INTEGER NOT NULL DEFAULT 0,
  legacy_uuid TEXT,
  owner_user_id TEXT,
  project_id TEXT,
  description TEXT,
  current_listing_id TEXT,
  current_release_id TEXT,
  latest_released_version TEXT,
  manifest_snapshot_json TEXT NOT NULL DEFAULT '{}',
  version INTEGER NOT NULL DEFAULT 0,
  submitted_at TIMESTAMPTZ,
  approved_at TIMESTAMPTZ,
  released_at TIMESTAMPTZ,
  suspended_at TIMESTAMPTZ,
  retired_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_applicationlication_tenant_org_app_no_key UNIQUE (tenant_id, organization_id, app_no),
  CONSTRAINT appstore_applicationlication_tenant_org_app_key_key UNIQUE (tenant_id, organization_id, app_key),
  CONSTRAINT appstore_applicationlication_tenant_org_app_slug_key UNIQUE (tenant_id, organization_id, app_slug)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_status
  ON appstore_application (tenant_id, organization_id, distribution_status, review_status, updated_at DESC);
```

## appstore_application_dependency

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_dependency (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_id TEXT NOT NULL,
  dependency_app_id TEXT,
  dependency_key TEXT NOT NULL,
  dependency_kind TEXT NOT NULL,
  version_requirement TEXT,
  dependency_status TEXT NOT NULL,
  metadata_json TEXT NOT NULL DEFAULT '{}',
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, app_id, dependency_key, dependency_kind)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_catalog_chart_snapshot

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_chart_snapshot (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  chart_code TEXT NOT NULL,
  snapshot_date TEXT NOT NULL,
  locale TEXT NOT NULL DEFAULT 'en-US',
  platform_scope TEXT NOT NULL DEFAULT 'ALL',
  ranking_json TEXT NOT NULL,
  generated_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, chart_code, snapshot_date, locale, platform_scope)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_catalog_collection

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_collection (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  collection_code TEXT NOT NULL,
  collection_type TEXT NOT NULL,
  collection_status TEXT NOT NULL,
  audience_scope TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  cover_media_resource_id TEXT,
  starts_at TIMESTAMPTZ,
  ends_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_catalog_collection_tenant_org_code_key UNIQUE (tenant_id, organization_id, collection_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_catalog_collection_item

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_collection_item (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  collection_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  highlight_json TEXT NOT NULL DEFAULT '{}',
  starts_at TIMESTAMPTZ,
  ends_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_catalog_collection_item_tenant_org_collection_listing_key UNIQUE (tenant_id, organization_id, collection_id, listing_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_catalog_collection_localization

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_collection_localization (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  collection_id TEXT NOT NULL,
  locale TEXT NOT NULL,
  display_name TEXT NOT NULL,
  description TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_catalog_collection_localization_tenant_org_collection_locale_key UNIQUE (tenant_id, organization_id, collection_id, locale)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_catalog_featured_slot

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_featured_slot (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  slot_code TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  slot_status TEXT NOT NULL,
  audience_scope TEXT NOT NULL,
  platform_scope TEXT NOT NULL DEFAULT 'ALL',
  region_scope_json TEXT NOT NULL DEFAULT '[]',
  starts_at TIMESTAMPTZ NOT NULL,
  ends_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_catalog_featured_slot_tenant_org_slot_starts_key UNIQUE (tenant_id, organization_id, slot_code, starts_at)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_category

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_category (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  category_code TEXT NOT NULL,
  parent_category_id TEXT,
  category_level INTEGER NOT NULL DEFAULT 1,
  category_status TEXT NOT NULL,
  sort_order INTEGER NOT NULL DEFAULT 0,
  icon_media_resource_id TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_category_tenant_organization_code_key
    UNIQUE (tenant_id, organization_id, category_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_category_localization

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_category_localization (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  category_id TEXT NOT NULL,
  locale TEXT NOT NULL,
  display_name TEXT NOT NULL,
  description TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_category_localization_tenant_organization_category_locale_key
    UNIQUE (tenant_id, organization_id, category_id, locale)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_compliance_permission_disclosure

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_compliance_permission_disclosure (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  permission_code TEXT NOT NULL,
  usage_purpose TEXT NOT NULL,
  is_required INTEGER NOT NULL DEFAULT 1,
  disclosure_status TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, permission_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_compliance_profile

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_compliance_profile (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  compliance_version INTEGER NOT NULL DEFAULT 1,
  privacy_nutrition_json TEXT NOT NULL DEFAULT '{}',
  content_rating_questionnaire_json TEXT NOT NULL DEFAULT '{}',
  data_safety_json TEXT NOT NULL DEFAULT '{}',
  target_audience_json TEXT NOT NULL DEFAULT '{}',
  compliance_status TEXT NOT NULL,
  reviewed_by TEXT,
  reviewed_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, compliance_version)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_download_grant

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_download_grant (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  grant_no TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  release_id TEXT NOT NULL,
  artifact_id TEXT NOT NULL,
  user_id TEXT,
  grant_status TEXT NOT NULL,
  grant_reason TEXT NOT NULL,
  expires_at TIMESTAMPTZ NOT NULL,
  consumed_at TIMESTAMPTZ,
  download_count INTEGER NOT NULL DEFAULT 0,
  max_download_count INTEGER NOT NULL DEFAULT 1,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, grant_no)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_download_grant_active
  ON appstore_download_grant (tenant_id, artifact_id, grant_status, expires_at);
```

## appstore_entitlement

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_entitlement (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_id TEXT NOT NULL,
  listing_id TEXT,
  subject_type TEXT NOT NULL,
  subject_id TEXT NOT NULL,
  entitlement_type TEXT NOT NULL,
  source_type TEXT NOT NULL,
  entitlement_status TEXT NOT NULL,
  starts_at TIMESTAMPTZ NOT NULL,
  expires_at TIMESTAMPTZ,
  grant_snapshot_json TEXT NOT NULL DEFAULT '{}',
  revoked_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, app_id, subject_type, subject_id, entitlement_type)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_entitlement_subject
  ON appstore_entitlement (tenant_id, subject_type, subject_id, entitlement_status, expires_at);
```

## appstore_idempotency_key

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_idempotency_key (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  scope TEXT NOT NULL,
  idempotency_key TEXT NOT NULL,
  request_hash TEXT NOT NULL,
  response_json TEXT,
  status TEXT NOT NULL,
  locked_until TEXT,
  expires_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, scope, idempotency_key)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_install_event

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_install_event (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  event_no TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  release_id TEXT,
  artifact_id TEXT,
  user_id TEXT,
  device_id TEXT,
  event_type TEXT NOT NULL,
  platform TEXT NOT NULL,
  architecture TEXT,
  event_status TEXT NOT NULL,
  source_channel TEXT,
  client_version TEXT,
  region_code TEXT,
  payload_snapshot_json TEXT NOT NULL DEFAULT '{}',
  occurred_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, event_no)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_install_event_listing
  ON appstore_install_event (tenant_id, listing_id, occurred_at DESC);
```

## appstore_application_listing

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  publisher_id TEXT NOT NULL,
  listing_no TEXT NOT NULL,
  app_id TEXT NOT NULL,
  app_key TEXT NOT NULL,
  listing_slug TEXT NOT NULL,
  listing_type TEXT NOT NULL,
  pricing_model TEXT NOT NULL,
  listing_status TEXT NOT NULL,
  storefront_visibility TEXT NOT NULL,
  review_status TEXT NOT NULL,
  primary_category_id TEXT,
  default_locale TEXT NOT NULL,
  age_rating_code TEXT,
  content_rating_json TEXT NOT NULL DEFAULT '{}',
  official_website_url TEXT,
  support_url TEXT,
  privacy_policy_url TEXT,
  comments_thread_id TEXT,
  commerce_product_id TEXT,
  current_release_id TEXT,
  featured_score INTEGER NOT NULL DEFAULT 0,
  download_count BIGINT NOT NULL DEFAULT 0,
  average_rating TEXT,
  rating_count INTEGER NOT NULL DEFAULT 0,
  version INTEGER NOT NULL DEFAULT 0,
  submitted_at TIMESTAMPTZ,
  published_at TIMESTAMPTZ,
  delisted_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_application_listing_tenant_org_listing_no_key UNIQUE (tenant_id, organization_id, listing_no),
  CONSTRAINT appstore_application_listing_tenant_org_app_id_key UNIQUE (tenant_id, organization_id, app_id),
  CONSTRAINT appstore_application_listing_tenant_org_listing_slug_key UNIQUE (tenant_id, organization_id, listing_slug)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_catalog
  ON appstore_application_listing (tenant_id, listing_status, storefront_visibility, published_at DESC);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_publisher
  ON appstore_application_listing (tenant_id, publisher_id, listing_status, updated_at DESC);
```

## appstore_application_listing_category_binding

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_category_binding (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  category_id TEXT NOT NULL,
  is_primary INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, category_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_listing_localization

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_localization (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  locale TEXT NOT NULL,
  display_name TEXT NOT NULL,
  subtitle TEXT,
  short_description TEXT NOT NULL,
  full_description TEXT NOT NULL,
  whats_new_summary TEXT,
  keywords_json TEXT NOT NULL DEFAULT '[]',
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, locale)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_listing_media

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_media (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  media_role TEXT NOT NULL,
  media_resource_id TEXT NOT NULL,
  drive_node_id TEXT,
  platform_scope TEXT NOT NULL DEFAULT 'ALL',
  sort_order INTEGER NOT NULL DEFAULT 0,
  locale TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, media_role, sort_order, locale)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_listing_metric_snapshot

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_metric_snapshot (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  snapshot_date TEXT NOT NULL,
  impression_count BIGINT NOT NULL DEFAULT 0,
  detail_view_count BIGINT NOT NULL DEFAULT 0,
  install_count BIGINT NOT NULL DEFAULT 0,
  uninstall_count BIGINT NOT NULL DEFAULT 0,
  update_count BIGINT NOT NULL DEFAULT 0,
  conversion_rate TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, snapshot_date)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_listing_submission

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_submission (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  release_id TEXT,
  submission_no TEXT NOT NULL,
  submission_type TEXT NOT NULL,
  submission_status TEXT NOT NULL,
  submitted_by TEXT NOT NULL,
  submitted_at TIMESTAMPTZ NOT NULL,
  payload_snapshot_json TEXT NOT NULL DEFAULT '{}',
  idempotency_key TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, submission_no),
  UNIQUE (tenant_id, listing_id, idempotency_key)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_listing_tag_binding

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_tag_binding (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  tag_id TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, tag_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_market_channel

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_market_channel (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  channel_code TEXT NOT NULL,
  channel_type TEXT NOT NULL,
  provider TEXT NOT NULL,
  channel_status TEXT NOT NULL,
  external_store_code TEXT,
  api_capability_json TEXT NOT NULL DEFAULT '{}',
  config_json TEXT NOT NULL DEFAULT '{}',
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, channel_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_market_release

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_market_release (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  release_id TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  market_release_no TEXT NOT NULL,
  external_app_id TEXT,
  external_release_id TEXT,
  external_track TEXT,
  market_status TEXT NOT NULL,
  rollout_percent INTEGER,
  countries_json TEXT NOT NULL DEFAULT '[]',
  store_url TEXT,
  external_status_json TEXT NOT NULL DEFAULT '{}',
  submitted_at TIMESTAMPTZ,
  approved_at TIMESTAMPTZ,
  released_at TIMESTAMPTZ,
  rejected_at TIMESTAMPTZ,
  last_synced_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, market_release_no),
  UNIQUE (tenant_id, release_id, channel_id)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_market_release_status
  ON appstore_market_release (tenant_id, channel_id, market_status, updated_at DESC);
```

## appstore_moderation_decision

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_moderation_decision (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  review_id TEXT NOT NULL,
  decision_no TEXT NOT NULL,
  decision_type TEXT NOT NULL,
  decision_status TEXT NOT NULL,
  reason_code TEXT,
  reason_detail TEXT,
  policy_reference TEXT,
  decided_by TEXT NOT NULL,
  decided_at TIMESTAMPTZ NOT NULL,
  payload_snapshot_json TEXT NOT NULL DEFAULT '{}',
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, decision_no)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_moderation_review

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_moderation_review (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  submission_id TEXT NOT NULL,
  review_no TEXT NOT NULL,
  review_status TEXT NOT NULL,
  priority TEXT NOT NULL,
  assigned_to TEXT,
  queue_code TEXT NOT NULL,
  sla_due_at TIMESTAMPTZ,
  started_at TIMESTAMPTZ,
  completed_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, review_no),
  UNIQUE (tenant_id, submission_id)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_moderation_queue
  ON appstore_moderation_review (tenant_id, review_status, priority, created_at ASC);
```

## appstore_publisher

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_publisher (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  publisher_no TEXT NOT NULL,
  publisher_type TEXT NOT NULL,
  display_name TEXT NOT NULL,
  legal_name TEXT,
  publisher_status TEXT NOT NULL,
  verification_status TEXT NOT NULL,
  contact_snapshot_json TEXT NOT NULL DEFAULT '{}',
  profile_snapshot_json TEXT NOT NULL DEFAULT '{}',
  website_url TEXT,
  support_email TEXT,
  logo_media_resource_id TEXT,
  owner_user_id TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  verified_at TIMESTAMPTZ,
  suspended_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, publisher_no),
  UNIQUE (tenant_id, organization_id, owner_user_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_publisher_member

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_publisher_member (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  publisher_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  member_role TEXT NOT NULL,
  member_status TEXT NOT NULL,
  invited_by TEXT,
  joined_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, publisher_id, user_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_publisher_verification

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_publisher_verification (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  publisher_id TEXT NOT NULL,
  verification_type TEXT NOT NULL,
  verification_status TEXT NOT NULL,
  credential_snapshot_json TEXT NOT NULL DEFAULT '{}',
  evidence_media_resource_id TEXT,
  reviewed_by TEXT,
  reviewed_at TIMESTAMPTZ,
  expires_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, publisher_id, verification_type)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_regional_availability

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_regional_availability (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  region_code TEXT NOT NULL,
  availability_status TEXT NOT NULL,
  effective_at TIMESTAMPTZ NOT NULL,
  expires_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, listing_id, region_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_release

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  release_no TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  version_name TEXT NOT NULL,
  version_code TEXT NOT NULL,
  build_number TEXT,
  release_status TEXT NOT NULL,
  minimum_os_version TEXT,
  release_notes_default_locale TEXT,
  manifest_snapshot_json TEXT NOT NULL DEFAULT '{}',
  submitted_at TIMESTAMPTZ,
  approved_at TIMESTAMPTZ,
  published_at TIMESTAMPTZ,
  retired_at TIMESTAMPTZ,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_application_release_tenant_org_release_no_key UNIQUE (tenant_id, organization_id, release_no),
  CONSTRAINT appstore_application_release_tenant_org_listing_channel_version_key UNIQUE (tenant_id, organization_id, listing_id, channel_id, version_code)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_release_update_check
  ON appstore_application_release (tenant_id, listing_id, release_status, published_at DESC);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_release_version
  ON appstore_application_release (tenant_id, version_id);
```

## appstore_application_release_artifact

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_artifact (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  release_id TEXT NOT NULL,
  artifact_no TEXT NOT NULL,
  platform TEXT NOT NULL,
  architecture TEXT NOT NULL,
  package_format TEXT NOT NULL,
  artifact_status TEXT NOT NULL,
  drive_node_id TEXT NOT NULL,
  media_resource_id TEXT,
  file_size_bytes TEXT NOT NULL,
  content_type TEXT NOT NULL,
  checksum_sha256 TEXT NOT NULL,
  signature_snapshot_json TEXT NOT NULL DEFAULT '{}',
  sbom_ref TEXT,
  provenance_ref TEXT,
  min_os_version TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  CONSTRAINT appstore_application_release_artifact_tenant_org_artifact_no_key UNIQUE (tenant_id, organization_id, artifact_no),
  CONSTRAINT appstore_application_release_artifact_tenant_org_release_platform_key UNIQUE (tenant_id, organization_id, release_id, platform, architecture, package_format)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_release_artifact_lookup
  ON appstore_application_release_artifact (tenant_id, release_id, platform, architecture, artifact_status);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_release_artifact_platform_release
  ON appstore_application_release_artifact (tenant_id, platform_release_id, artifact_status);
```

## appstore_application_release_channel

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_channel (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  channel_code TEXT NOT NULL,
  channel_type TEXT NOT NULL,
  channel_status TEXT NOT NULL,
  audience_scope TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, channel_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_release_note_localization

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_note_localization (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  release_id TEXT NOT NULL,
  locale TEXT NOT NULL,
  release_notes TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, release_id, locale)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_release_rollout

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_rollout (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  release_id TEXT NOT NULL,
  rollout_strategy TEXT NOT NULL,
  rollout_status TEXT NOT NULL,
  target_percentage INTEGER NOT NULL DEFAULT 100,
  current_percentage INTEGER NOT NULL DEFAULT 0,
  region_filter_json TEXT NOT NULL DEFAULT '[]',
  device_filter_json TEXT NOT NULL DEFAULT '{}',
  started_at TIMESTAMPTZ,
  completed_at TIMESTAMPTZ,
  paused_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, release_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_tag

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_tag (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  tag_code TEXT NOT NULL,
  tag_type TEXT NOT NULL,
  tag_status TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, tag_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_tag_localization

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_tag_localization (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  tag_id TEXT NOT NULL,
  locale TEXT NOT NULL,
  display_name TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, tag_id, locale)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_user_library_item

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_user_library_item (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  app_key TEXT NOT NULL,
  library_status TEXT NOT NULL,
  installed_release_id TEXT,
  installed_version_code TEXT,
  install_source TEXT NOT NULL,
  platform TEXT NOT NULL,
  architecture TEXT,
  device_id TEXT,
  last_checked_at TIMESTAMPTZ,
  installed_at TIMESTAMPTZ,
  updated_at TIMESTAMPTZ NOT NULL,
  removed_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, user_id, listing_id, platform)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_user_library
  ON appstore_user_library_item (tenant_id, user_id, library_status, updated_at DESC);
```

## appstore_user_wishlist_item

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_user_wishlist_item (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  wishlist_status TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, user_id, listing_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_operator_action

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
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
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_operator_action_target
  ON appstore_operator_action (tenant_id, target_type, target_id, occurred_at DESC);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_operator_action_actor
  ON appstore_operator_action (tenant_id, actor_id, occurred_at DESC);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_operator_action_code
  ON appstore_operator_action (tenant_id, action_code, occurred_at DESC);
```

## appstore_catalog_search_history

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_search_history (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  query_text TEXT NOT NULL,
  filters_json TEXT NOT NULL DEFAULT '{}',
  result_count INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_catalog_search_history_user
  ON appstore_catalog_search_history (tenant_id, user_id, created_at DESC);
```

## appstore_catalog_trending_term

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_trending_term (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  term TEXT NOT NULL,
  locale TEXT NOT NULL DEFAULT 'en',
  rank INTEGER NOT NULL,
  score REAL NOT NULL DEFAULT 0,
  snapshot_date TEXT NOT NULL,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (tenant_id, term, locale, snapshot_date)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_catalog_trending_term_snapshot
  ON appstore_catalog_trending_term (tenant_id, snapshot_date, rank);
```

## appstore_moderation_appeal

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_moderation_appeal (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  decision_id TEXT NOT NULL,
  review_id TEXT NOT NULL,
  appeal_no TEXT NOT NULL,
  appellant_user_id TEXT NOT NULL,
  appeal_reason TEXT NOT NULL,
  appeal_status TEXT NOT NULL DEFAULT 'pending',
  decided_by TEXT,
  decision_note TEXT,
  submitted_at TEXT NOT NULL,
  decided_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (tenant_id, appeal_no)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_moderation_appeal_status
  ON appstore_moderation_appeal (tenant_id, appeal_status, submitted_at);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_moderation_appeal_decision
  ON appstore_moderation_appeal (tenant_id, decision_id);
```

## appstore_feedback

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_feedback (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  user_id TEXT,
  feedback_type TEXT NOT NULL,
  content TEXT NOT NULL,
  contact TEXT,
  listing_id TEXT,
  app_key TEXT,
  status TEXT NOT NULL DEFAULT 'submitted',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_feedback_tenant
  ON appstore_feedback (tenant_id, status, created_at DESC);
```

## appstore_platform_dictionary

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_platform_dictionary (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL DEFAULT '0',
  platform_code TEXT NOT NULL,
  platform_family TEXT NOT NULL,
  os_vendor TEXT NOT NULL,
  package_formats JSONB NOT NULL DEFAULT '[]',
  identity_field TEXT NOT NULL,
  requires_store_review INTEGER NOT NULL DEFAULT 1,
  platform_status TEXT NOT NULL DEFAULT 'active',
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, platform_code)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_signing_credential

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_signing_credential (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  publisher_id TEXT NOT NULL,
  app_id TEXT,
  platform_code TEXT NOT NULL,
  credential_type TEXT NOT NULL,
  fingerprint_sha256 TEXT NOT NULL,
  certificate_subject TEXT,
  valid_from TIMESTAMPTZ,
  valid_until TIMESTAMPTZ,
  credential_status TEXT NOT NULL,
  rotated_from_credential_id TEXT,
  evidence_media_resource_id TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, fingerprint_sha256)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_signing_credential_publisher
  ON appstore_signing_credential (tenant_id, publisher_id, platform_code, credential_status);
```

## appstore_rating_distribution_snapshot

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_rating_distribution_snapshot (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  snapshot_date TEXT NOT NULL,
  star_1_count INTEGER NOT NULL DEFAULT 0,
  star_2_count INTEGER NOT NULL DEFAULT 0,
  star_3_count INTEGER NOT NULL DEFAULT 0,
  star_4_count INTEGER NOT NULL DEFAULT 0,
  star_5_count INTEGER NOT NULL DEFAULT 0,
  rating_avg NUMERIC(4,2),
  rating_count INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, listing_id, snapshot_date)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_promo_code_batch

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_promo_code_batch (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  release_id TEXT,
  batch_no TEXT NOT NULL,
  purpose TEXT NOT NULL DEFAULT 'promotional',
  total_count INTEGER NOT NULL DEFAULT 0,
  redeemed_count INTEGER NOT NULL DEFAULT 0,
  starts_at TIMESTAMPTZ,
  expires_at TIMESTAMPTZ,
  batch_status TEXT NOT NULL DEFAULT 'active',
  created_by TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, batch_no)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_promo_code

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_promo_code (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  batch_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  code_hash TEXT NOT NULL,
  code_hint TEXT,
  code_status TEXT NOT NULL DEFAULT 'active',
  redeemed_by TEXT,
  redeemed_at TIMESTAMPTZ,
  expires_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, code_hash)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_promo_code_batch
  ON appstore_promo_code (tenant_id, batch_id, code_status);
```

## appstore_catalog_search_doc

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_catalog_search_doc (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  locale TEXT NOT NULL,
  display_name TEXT NOT NULL,
  subtitle TEXT,
  keywords TEXT NOT NULL DEFAULT '',
  short_description TEXT,
  platform_codes TEXT NOT NULL DEFAULT '[]',
  popularity_score NUMERIC(12,4) NOT NULL DEFAULT 0,
  doc_status TEXT NOT NULL DEFAULT 'active',
  indexed_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, listing_id, locale)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_catalog_search_doc_lookup
  ON appstore_catalog_search_doc (tenant_id, locale, doc_status, popularity_score DESC);
```

## appstore_analytics_metric_daily

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_analytics_metric_daily (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  subject_type TEXT NOT NULL,
  subject_id TEXT NOT NULL,
  metric_code TEXT NOT NULL,
  platform_code TEXT NOT NULL DEFAULT 'ALL',
  region_code TEXT NOT NULL DEFAULT 'GLOBAL',
  metric_value NUMERIC(18,4) NOT NULL DEFAULT 0,
  snapshot_date TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, subject_type, subject_id, metric_code, platform_code, region_code, snapshot_date)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_analytics_metric_daily_subject
  ON appstore_analytics_metric_daily (tenant_id, subject_type, subject_id, snapshot_date DESC);
```

## appstore_user_category

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_user_category (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  owner_user_id TEXT NOT NULL,
  name TEXT NOT NULL,
  description TEXT,
  icon_media_resource_id TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0,
  category_status TEXT NOT NULL,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (tenant_id, owner_user_id, name)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_user_category_owner
  ON appstore_user_category (tenant_id, owner_user_id, category_status, sort_order);
```

## appstore_user_category_item

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_user_category_item (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  user_category_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  note TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL,
  UNIQUE (user_category_id, listing_id)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_user_category_item_category
  ON appstore_user_category_item (tenant_id, user_category_id, sort_order);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_user_category_item_listing
  ON appstore_user_category_item (tenant_id, listing_id);
```

## appstore_user_store_share

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_user_store_share (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  owner_user_id TEXT NOT NULL,
  share_token TEXT NOT NULL,
  title TEXT NOT NULL,
  description TEXT,
  share_scope TEXT NOT NULL,
  selected_category_ids_json TEXT NOT NULL DEFAULT '[]',
  share_visibility TEXT NOT NULL,
  share_status TEXT NOT NULL,
  expires_at TIMESTAMPTZ,
  view_count BIGINT NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL
);
```

### Indexes

```sql
CREATE UNIQUE INDEX IF NOT EXISTS uk_appstore_user_store_share_token
  ON appstore_user_store_share (share_token);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_user_store_share_owner
  ON appstore_user_store_share (tenant_id, owner_user_id, share_status);
```

## appstore_web_rate_limit_bucket

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_web_rate_limit_bucket (
  bucket_key TEXT PRIMARY KEY,
  window_start TIMESTAMPTZ NOT NULL,
  request_count BIGINT NOT NULL DEFAULT 0
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_web_rate_limit_bucket_window
  ON appstore_web_rate_limit_bucket (window_start);
```

## appstore_web_idempotency_entry

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_web_idempotency_entry (
  idempotency_key TEXT PRIMARY KEY,
  fingerprint TEXT NOT NULL,
  response_status INTEGER,
  response_content_type TEXT,
  response_body BYTEA,
  expires_at TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_web_idempotency_entry_expires
  ON appstore_web_idempotency_entry (expires_at);
```

## appstore_application_listing_iap_item

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_iap_item (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  iap_no TEXT NOT NULL,
  iap_type TEXT NOT NULL,
  sku TEXT NOT NULL,
  display_name TEXT NOT NULL,
  price_cents INTEGER NOT NULL DEFAULT 0,
  currency_code TEXT NOT NULL DEFAULT 'USD',
  subscription_period TEXT,
  status TEXT NOT NULL DEFAULT 'active',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (tenant_id, listing_id, iap_no),
  UNIQUE (tenant_id, listing_id, sku)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_iap_item_listing
  ON appstore_application_listing_iap_item (tenant_id, listing_id, status);
```

## appstore_application_release_beta_invite

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_beta_invite (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  release_id TEXT NOT NULL,
  invitee_user_id TEXT,
  invitee_email TEXT,
  invite_status TEXT NOT NULL DEFAULT 'pending',
  invited_by TEXT NOT NULL,
  invited_at TEXT NOT NULL,
  accepted_at TEXT,
  revoked_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (tenant_id, release_id, invitee_email)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_release_beta_invite_release
  ON appstore_application_release_beta_invite (tenant_id, release_id, invite_status);
```

## appstore_application_listing_rating

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_rating (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  rating INTEGER NOT NULL,
  title TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (tenant_id, listing_id, user_id)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_rating_listing
  ON appstore_application_listing_rating (tenant_id, listing_id, created_at DESC);
```

## appstore_application_platform

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_platform (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_id TEXT NOT NULL,
  platform_code TEXT NOT NULL,
  platform_status TEXT NOT NULL DEFAULT 'draft',
  package_identity TEXT NOT NULL,
  external_store_app_id TEXT,
  min_os_version TEXT,
  target_os_version TEXT,
  supported_architectures JSONB NOT NULL DEFAULT '[]',
  device_families JSONB NOT NULL DEFAULT '[]',
  compatibility_json JSONB NOT NULL DEFAULT '{}',
  distribution_mode TEXT NOT NULL DEFAULT 'store',
  config_json JSONB NOT NULL DEFAULT '{}',
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, app_id, platform_code),
  UNIQUE (tenant_id, platform_code, package_identity)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_platform_app
  ON appstore_application_platform (tenant_id, app_id, platform_status);
```

## appstore_application_download_profile

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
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
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_platform_release

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_platform_release (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_platform_id TEXT NOT NULL,
  channel_id TEXT NOT NULL,
  release_no TEXT NOT NULL,
  version_name TEXT NOT NULL,
  version_code BIGINT NOT NULL,
  release_status TEXT NOT NULL,
  release_phase TEXT NOT NULL DEFAULT 'production',
  force_update_flag INTEGER NOT NULL DEFAULT 0,
  min_supported_version_code BIGINT,
  kill_switch_flag INTEGER NOT NULL DEFAULT 0,
  manifest_snapshot_json JSONB NOT NULL DEFAULT '{}',
  submitted_at TIMESTAMPTZ,
  approved_at TIMESTAMPTZ,
  published_at TIMESTAMPTZ,
  retired_at TIMESTAMPTZ,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, release_no),
  UNIQUE (tenant_id, app_platform_id, channel_id, version_code)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_platform_release_update_check
  ON appstore_application_platform_release (tenant_id, app_platform_id, release_status, version_code DESC);
```

## appstore_application_listing_review

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_review (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  release_id TEXT,
  platform_code TEXT,
  rating INTEGER NOT NULL CHECK (rating BETWEEN 1 AND 5),
  title TEXT,
  review_body TEXT NOT NULL DEFAULT '',
  locale TEXT,
  review_status TEXT NOT NULL DEFAULT 'published',
  developer_reply TEXT,
  developer_user_id TEXT,
  developer_reply_at TIMESTAMPTZ,
  helpful_count INTEGER NOT NULL DEFAULT 0,
  report_count INTEGER NOT NULL DEFAULT 0,
  edited_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, listing_id, user_id)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_review_listing
  ON appstore_application_listing_review (tenant_id, listing_id, review_status, created_at DESC);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_review_release
  ON appstore_application_listing_review (tenant_id, release_id, created_at DESC);
```

## appstore_application_listing_review_vote

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_review_vote (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  review_id TEXT NOT NULL,
  user_id TEXT NOT NULL,
  vote_value INTEGER NOT NULL DEFAULT 1,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, review_id, user_id)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_listing_review_report

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_review_report (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  review_id TEXT NOT NULL,
  reporter_user_id TEXT NOT NULL,
  report_reason_code TEXT NOT NULL,
  report_note TEXT,
  report_status TEXT NOT NULL DEFAULT 'open',
  handled_by TEXT,
  handled_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, review_id, reporter_user_id)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_review_report_status
  ON appstore_application_listing_review_report (tenant_id, report_status, created_at ASC);
```

## appstore_application_listing_price

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_listing_price (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  listing_id TEXT NOT NULL,
  region_code TEXT NOT NULL DEFAULT 'GLOBAL',
  currency_code TEXT NOT NULL,
  price_amount NUMERIC(12,2) NOT NULL DEFAULT 0,
  price_tier_code TEXT,
  pricing_mode TEXT NOT NULL DEFAULT 'free',
  starts_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  ends_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, listing_id, region_code, starts_at)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_price_lookup
  ON appstore_application_listing_price (tenant_id, listing_id, region_code, starts_at DESC);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_listing_price_app ON appstore_application_listing_price (application_id, region_code, starts_at);
```

## appstore_application_release_tester_group

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_tester_group (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  app_id TEXT NOT NULL,
  group_no TEXT NOT NULL,
  group_name TEXT NOT NULL,
  group_type TEXT NOT NULL DEFAULT 'external',
  group_status TEXT NOT NULL DEFAULT 'active',
  max_testers INTEGER,
  created_by TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, group_no)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_application_release_tester_group_member

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_release_tester_group_member (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  group_id TEXT NOT NULL,
  user_id TEXT,
  contact_email TEXT NOT NULL,
  member_status TEXT NOT NULL DEFAULT 'invited',
  added_by TEXT,
  added_at TIMESTAMPTZ,
  removed_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, group_id, contact_email)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_release_tester_group_member_group
  ON appstore_application_release_tester_group_member (tenant_id, group_id, member_status);
```

## appstore_application_sku

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_sku (
  id BIGINT NOT NULL PRIMARY KEY,
  uuid VARCHAR(64) NOT NULL,
  tenant_id BIGINT NOT NULL,
  organization_id BIGINT NOT NULL DEFAULT 0,
  app_id TEXT NOT NULL,
  sku_code VARCHAR(64) NOT NULL,
  sku_kind VARCHAR(32) NOT NULL DEFAULT 'release',
  sku_status VARCHAR(24) NOT NULL DEFAULT 'draft',
  is_default BOOLEAN NOT NULL DEFAULT FALSE,
  display_priority INTEGER NOT NULL DEFAULT 0,
  version_name VARCHAR(64) NOT NULL,
  version_code BIGINT NOT NULL,
  development_tool VARCHAR(64),
  development_model VARCHAR(128),
  model_provider VARCHAR(64),
  primary_owner_user_id BIGINT,
  git_ref VARCHAR(255),
  source_template_id BIGINT,
  source_template_version_id BIGINT,
  manifest_snapshot_json JSONB NOT NULL DEFAULT '{}'::jsonb,
  attribute_summary JSONB NOT NULL DEFAULT '{}'::jsonb,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  data_scope INTEGER NOT NULL DEFAULT 0,
  status INTEGER NOT NULL DEFAULT 1,
  version BIGINT NOT NULL DEFAULT 0,
  activated_at TIMESTAMPTZ,
  defaulted_at TIMESTAMPTZ,
  deprecated_at TIMESTAMPTZ,
  retired_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_by BIGINT,
  updated_by BIGINT,
  deleted_by BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT uk_appstore_application_sku_uuid UNIQUE (uuid),
  CONSTRAINT chk_appstore_application_sku_kind
    CHECK (sku_kind IN ('release', 'beta', 'canary', 'edition', 'custom')),
  CONSTRAINT chk_appstore_application_sku_status
    CHECK (
      sku_status IN (
        'draft',
        'pending_review',
        'approved',
        'published',
        'deprecated',
        'retired'
      )
    ),
  CONSTRAINT chk_appstore_application_sku_version_code CHECK (version_code >= 0),
  CONSTRAINT chk_appstore_application_sku_display_priority CHECK (display_priority >= 0)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_list
  ON appstore_application_sku (tenant_id, app_id, sku_status, display_priority, version_code DESC, id);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_version
  ON appstore_application_sku (tenant_id, app_id, version_code);
```

## appstore_application_sku_attribute

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_sku_attribute (
  id BIGINT NOT NULL PRIMARY KEY,
  uuid VARCHAR(64) NOT NULL,
  tenant_id BIGINT NOT NULL,
  organization_id BIGINT NOT NULL DEFAULT 0,
  app_sku_id BIGINT NOT NULL,
  attribute_group VARCHAR(64) NOT NULL,
  attribute_key VARCHAR(128) NOT NULL,
  attribute_value TEXT,
  value_type VARCHAR(24) NOT NULL DEFAULT 'string',
  enum_code VARCHAR(128),
  unit VARCHAR(32),
  locale VARCHAR(16) NOT NULL DEFAULT '',
  is_public BOOLEAN NOT NULL DEFAULT TRUE,
  sort_weight INTEGER NOT NULL DEFAULT 0,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  status INTEGER NOT NULL DEFAULT 1,
  version BIGINT NOT NULL DEFAULT 0,
  deleted_at TIMESTAMPTZ,
  created_by BIGINT,
  updated_by BIGINT,
  deleted_by BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT uk_appstore_application_sku_attribute_uuid UNIQUE (uuid),
  CONSTRAINT chk_appstore_application_sku_attribute_value_type
    CHECK (value_type IN ('string', 'int', 'decimal', 'bool', 'json', 'enum', 'ref')),
  CONSTRAINT chk_appstore_application_sku_attribute_sort_weight CHECK (sort_weight >= 0)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_attribute_sku
  ON appstore_application_sku_attribute (tenant_id, app_sku_id, attribute_group, sort_weight, id);
```

## appstore_application_sku_model

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_sku_model (
  id BIGINT NOT NULL PRIMARY KEY,
  uuid VARCHAR(64) NOT NULL,
  tenant_id BIGINT NOT NULL,
  organization_id BIGINT NOT NULL DEFAULT 0,
  app_sku_id BIGINT NOT NULL,
  model_key VARCHAR(128) NOT NULL,
  model_provider VARCHAR(64),
  implementation_role VARCHAR(32) NOT NULL DEFAULT 'primary',
  implementation_scope VARCHAR(64),
  weight INTEGER NOT NULL DEFAULT 100,
  enabled BOOLEAN NOT NULL DEFAULT TRUE,
  config_snapshot JSONB NOT NULL DEFAULT '{}'::jsonb,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  status INTEGER NOT NULL DEFAULT 1,
  version BIGINT NOT NULL DEFAULT 0,
  deleted_at TIMESTAMPTZ,
  created_by BIGINT,
  updated_by BIGINT,
  deleted_by BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT uk_appstore_application_sku_model_uuid UNIQUE (uuid),
  CONSTRAINT chk_appstore_application_sku_model_role
    CHECK (implementation_role IN ('primary', 'assistant', 'reviewer', 'fallback')),
  CONSTRAINT chk_appstore_application_sku_model_weight CHECK (weight >= 0)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_model_sku
  ON appstore_application_sku_model (tenant_id, app_sku_id, enabled, implementation_role, id);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_model_model
  ON appstore_application_sku_model (tenant_id, model_provider, model_key);
```

## appstore_application_sku_contributor

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_sku_contributor (
  id BIGINT NOT NULL PRIMARY KEY,
  uuid VARCHAR(64) NOT NULL,
  tenant_id BIGINT NOT NULL,
  organization_id BIGINT NOT NULL DEFAULT 0,
  app_sku_id BIGINT NOT NULL,
  user_id BIGINT NOT NULL,
  contributor_role VARCHAR(32) NOT NULL DEFAULT 'developer',
  contribution_share INTEGER,
  joined_at TIMESTAMPTZ,
  left_at TIMESTAMPTZ,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  status INTEGER NOT NULL DEFAULT 1,
  version BIGINT NOT NULL DEFAULT 0,
  deleted_at TIMESTAMPTZ,
  created_by BIGINT,
  updated_by BIGINT,
  deleted_by BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT uk_appstore_application_sku_contributor_uuid UNIQUE (uuid),
  CONSTRAINT chk_appstore_application_sku_contributor_role
    CHECK (contributor_role IN ('owner', 'developer', 'reviewer', 'publisher')),
  CONSTRAINT chk_appstore_application_sku_contributor_share
    CHECK (contribution_share IS NULL OR (contribution_share >= 0 AND contribution_share <= 100)),
  CONSTRAINT chk_appstore_application_sku_contributor_period
    CHECK (left_at IS NULL OR joined_at IS NULL OR left_at >= joined_at)
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_contributor_sku
  ON appstore_application_sku_contributor (tenant_id, app_sku_id, contributor_role, id);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_sku_contributor_user
  ON appstore_application_sku_contributor (tenant_id, user_id, contributor_role, app_sku_id);
```

## appstore_application_deployment_binding

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_deployment_binding (
  id BIGINT NOT NULL PRIMARY KEY,
  uuid VARCHAR(64) NOT NULL,
  tenant_id BIGINT NOT NULL,
  organization_id BIGINT NOT NULL DEFAULT 0,
  app_id TEXT NOT NULL,
  app_sku_id BIGINT,
  deploy_app_id BIGINT NOT NULL,
  deploy_app_uuid VARCHAR(36),
  deploy_deployment_id BIGINT,
  deploy_deployment_uuid VARCHAR(64),
  environment VARCHAR(16) NOT NULL DEFAULT 'production',
  platform_code VARCHAR(64) NOT NULL DEFAULT '',
  binding_role VARCHAR(24) NOT NULL DEFAULT 'primary',
  binding_status VARCHAR(24) NOT NULL DEFAULT 'pending',
  is_default BOOLEAN NOT NULL DEFAULT FALSE,
  config_snapshot JSONB NOT NULL DEFAULT '{}'::jsonb,
  sync_status VARCHAR(24),
  last_synced_at TIMESTAMPTZ,
  metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
  status INTEGER NOT NULL DEFAULT 1,
  version BIGINT NOT NULL DEFAULT 0,
  deleted_at TIMESTAMPTZ,
  created_by BIGINT,
  updated_by BIGINT,
  deleted_by BIGINT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT uk_appstore_application_deployment_binding_uuid UNIQUE (uuid),
  CONSTRAINT chk_appstore_application_deployment_binding_environment
    CHECK (environment IN ('development', 'test', 'staging', 'demo', 'production')),
  CONSTRAINT chk_appstore_application_deployment_binding_role
    CHECK (binding_role IN ('primary', 'canary', 'backup', 'shadow')),
  CONSTRAINT chk_appstore_application_deployment_binding_status
    CHECK (binding_status IN ('pending', 'active', 'degraded', 'invalid', 'revoked')),
  CONSTRAINT chk_appstore_application_deployment_binding_sync_status
    CHECK (sync_status IS NULL OR sync_status IN ('synced', 'stale', 'unknown', 'error'))
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_deployment_binding_app
  ON appstore_application_deployment_binding (tenant_id, app_id, environment, binding_status, id);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_deployment_binding_deploy_app
  ON appstore_application_deployment_binding (tenant_id, deploy_app_id, environment);
```

## appstore_application_version

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_application_version (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  application_id TEXT NOT NULL,
  -- Identity slice formerly owned by the IAM application template.
  app_key TEXT NOT NULL,
  app_type TEXT NOT NULL,
  package_name TEXT,
  bundle_id TEXT,
  desktop_app_id TEXT,
  default_access_permissions_json TEXT NOT NULL DEFAULT '[]',
  runtime_config_json TEXT NOT NULL DEFAULT '{}',
  manifest_hash TEXT,
  -- Version attributes.
  version_name TEXT NOT NULL,
  version_code TEXT NOT NULL,
  channel_code TEXT NOT NULL DEFAULT 'stable',
  version_status TEXT NOT NULL DEFAULT 'draft',
  published_at TIMESTAMPTZ,
  retired_at TIMESTAMPTZ,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE (tenant_id, application_id, version_code),
  CONSTRAINT chk_appstore_application_version_status
    CHECK (version_status IN ('draft', 'pending_review', 'approved', 'published', 'deprecated', 'retired'))
);
```

### Indexes

```sql
CREATE UNIQUE INDEX IF NOT EXISTS uk_appstore_application_version_app_key
  ON appstore_application_version (tenant_id, app_key);
```

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_application_version_list
  ON appstore_application_version (tenant_id, application_id, version_status, version_code DESC, id);
```

## appstore_expert_catalog

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_expert_catalog (
  id TEXT PRIMARY KEY,
  tenant_id TEXT NOT NULL,
  organization_id TEXT NOT NULL DEFAULT '0',
  expert_code TEXT NOT NULL,
  expert_name TEXT NOT NULL,
  description TEXT,
  category_code TEXT,
  -- Presentation payload that the storefront renders: nickname, tags, prompts,
  -- avatar, popularity, rating, badge, and usage counters.
  profile_json TEXT NOT NULL DEFAULT '{}',
  expert_status TEXT NOT NULL DEFAULT 'draft',
  visibility INTEGER NOT NULL DEFAULT 0,
  featured BOOLEAN NOT NULL DEFAULT FALSE,
  sort_weight INTEGER NOT NULL DEFAULT 0,
  owner_user_id TEXT,
  version BIGINT NOT NULL DEFAULT 0,
  published_at TIMESTAMPTZ,
  deleted_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT chk_appstore_expert_catalog_status
    CHECK (expert_status IN ('draft', 'published', 'hidden', 'retired'))
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_listing_visibility_policy

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_listing_visibility_policy (
  tenant_id TEXT PRIMARY KEY,
  role_restriction_enabled BOOLEAN NOT NULL DEFAULT FALSE,
  version BIGINT NOT NULL DEFAULT 1,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_by TEXT NOT NULL DEFAULT '0',
  CONSTRAINT ck_appstore_listing_visibility_policy_version CHECK (version > 0)
);
```

### Indexes

_Canonical index definitions are carried in the baseline and ordered migrations._

## appstore_listing_visibility_grant

- profile: appstore_entity
- complianceLevel: L2

### DDL

```sql
CREATE TABLE IF NOT EXISTS appstore_listing_visibility_grant (
  tenant_id TEXT NOT NULL,
  listing_id TEXT NOT NULL,
  role_code VARCHAR(128) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY (tenant_id, listing_id, role_code),
  CONSTRAINT ck_appstore_listing_visibility_grant_role_code
    CHECK (role_code ~ '^[a-z][a-z0-9_.-]{0,127}$')
);
```

### Indexes

```sql
CREATE INDEX IF NOT EXISTS idx_appstore_listing_visibility_grant_role
  ON appstore_listing_visibility_grant (tenant_id, role_code, listing_id);
```
