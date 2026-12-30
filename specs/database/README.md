# appstore Database Registry

This directory is a deprecated compatibility mirror retained for `tools/verify-appstore-design.mjs`.
The canonical database lifecycle assets live under `database/`; the published table contract lives
under `docs/schema-registry/`.

- Canonical contract: `database/contract/schema.yaml`
- Canonical table registry: `database/contract/table-registry.json`
- Published schema registry: `docs/schema-registry/tables/001-appstore.yaml`
- Baseline and migrations: `database/ddl/baseline/postgres/` and `database/migrations/postgres/`
- Current table count: 77

## Module Prefix

| Prefix | Owner | Domain |
| --- | --- | --- |
| `appstore_` | sdkwork-appstore | appstore, extending standard ecosystem |

## Serialization

| Logical type | API/SDK expression |
| --- | --- |
| int64 | string |
| decimal | string |
| instant | ISO-8601 UTC |
| enum | string token |

## Table Catalog

| Table | Profile | Write owner |
| --- | --- | --- |
| `appstore_application` | appstore_entity | appstore-platform |
| `appstore_application_dependency` | appstore_entity | appstore-platform |
| `appstore_catalog_chart_snapshot` | appstore_entity | appstore-platform |
| `appstore_catalog_collection` | appstore_entity | appstore-platform |
| `appstore_catalog_collection_item` | appstore_entity | appstore-platform |
| `appstore_catalog_collection_localization` | appstore_entity | appstore-platform |
| `appstore_catalog_featured_slot` | appstore_entity | appstore-platform |
| `appstore_category` | appstore_entity | appstore-platform |
| `appstore_category_localization` | appstore_entity | appstore-platform |
| `appstore_compliance_permission_disclosure` | appstore_entity | appstore-platform |
| `appstore_compliance_profile` | appstore_entity | appstore-platform |
| `appstore_download_grant` | appstore_entity | appstore-platform |
| `appstore_entitlement` | appstore_entity | appstore-platform |
| `appstore_idempotency_key` | appstore_entity | appstore-platform |
| `appstore_install_event` | appstore_entity | appstore-platform |
| `appstore_application_listing` | appstore_entity | appstore-platform |
| `appstore_application_listing_category_binding` | appstore_entity | appstore-platform |
| `appstore_application_listing_localization` | appstore_entity | appstore-platform |
| `appstore_application_listing_media` | appstore_entity | appstore-platform |
| `appstore_application_listing_metric_snapshot` | appstore_entity | appstore-platform |
| `appstore_application_listing_submission` | appstore_entity | appstore-platform |
| `appstore_application_listing_tag_binding` | appstore_entity | appstore-platform |
| `appstore_market_channel` | appstore_entity | appstore-platform |
| `appstore_market_release` | appstore_entity | appstore-platform |
| `appstore_moderation_decision` | appstore_entity | appstore-platform |
| `appstore_moderation_review` | appstore_entity | appstore-platform |
| `appstore_publisher` | appstore_entity | appstore-platform |
| `appstore_publisher_member` | appstore_entity | appstore-platform |
| `appstore_publisher_verification` | appstore_entity | appstore-platform |
| `appstore_regional_availability` | appstore_entity | appstore-platform |
| `appstore_application_release` | appstore_entity | appstore-platform |
| `appstore_application_release_artifact` | appstore_entity | appstore-platform |
| `appstore_application_release_channel` | appstore_entity | appstore-platform |
| `appstore_application_release_note_localization` | appstore_entity | appstore-platform |
| `appstore_application_release_rollout` | appstore_entity | appstore-platform |
| `appstore_tag` | appstore_entity | appstore-platform |
| `appstore_tag_localization` | appstore_entity | appstore-platform |
| `appstore_user_library_item` | appstore_entity | appstore-platform |
| `appstore_user_wishlist_item` | appstore_entity | appstore-platform |
| `appstore_operator_action` | appstore_entity | appstore-platform |
| `appstore_catalog_search_history` | appstore_entity | appstore-platform |
| `appstore_catalog_trending_term` | appstore_entity | appstore-platform |
| `appstore_moderation_appeal` | appstore_entity | appstore-platform |
| `appstore_feedback` | appstore_entity | appstore-platform |
| `appstore_platform_dictionary` | appstore_entity | appstore-platform |
| `appstore_signing_credential` | appstore_entity | appstore-platform |
| `appstore_rating_distribution_snapshot` | appstore_entity | appstore-platform |
| `appstore_promo_code_batch` | appstore_entity | appstore-platform |
| `appstore_promo_code` | appstore_entity | appstore-platform |
| `appstore_catalog_search_doc` | appstore_entity | appstore-platform |
| `appstore_analytics_metric_daily` | appstore_entity | appstore-platform |
| `appstore_user_category` | appstore_entity | appstore-platform |
| `appstore_user_category_item` | appstore_entity | appstore-platform |
| `appstore_user_store_share` | appstore_entity | appstore-platform |
| `appstore_web_rate_limit_bucket` | appstore_entity | appstore-platform |
| `appstore_web_idempotency_entry` | appstore_entity | appstore-platform |
| `appstore_application_listing_iap_item` | appstore_entity | appstore-platform |
| `appstore_application_release_beta_invite` | appstore_entity | appstore-platform |
| `appstore_application_listing_rating` | appstore_entity | appstore-platform |
| `appstore_application_platform` | appstore_entity | appstore-platform |
| `appstore_application_download_profile` | appstore_entity | appstore-platform |
| `appstore_application_platform_release` | appstore_entity | appstore-platform |
| `appstore_application_listing_review` | appstore_entity | appstore-platform |
| `appstore_application_listing_review_vote` | appstore_entity | appstore-platform |
| `appstore_application_listing_review_report` | appstore_entity | appstore-platform |
| `appstore_application_listing_price` | appstore_entity | appstore-platform |
| `appstore_application_release_tester_group` | appstore_entity | appstore-platform |
| `appstore_application_release_tester_group_member` | appstore_entity | appstore-platform |
| `appstore_application_sku` | appstore_entity | appstore-platform |
| `appstore_application_sku_attribute` | appstore_entity | appstore-platform |
| `appstore_application_sku_model` | appstore_entity | appstore-platform |
| `appstore_application_sku_contributor` | appstore_entity | appstore-platform |
| `appstore_application_deployment_binding` | appstore_entity | appstore-platform |
| `appstore_application_version` | appstore_entity | appstore-platform |
| `appstore_expert_catalog` | appstore_entity | appstore-platform |
| `appstore_listing_visibility_policy` | appstore_entity | appstore-platform |
| `appstore_listing_visibility_grant` | appstore_entity | appstore-platform |
