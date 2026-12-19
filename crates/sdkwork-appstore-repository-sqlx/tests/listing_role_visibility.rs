//! Role visibility for the App Store listing catalog, over the real SQLx
//! repositories and SQLite baseline schema.

use chrono::Utc;
use sqlx::SqlitePool;

use sdkwork_appstore_catalog_service::context::AppstoreRequestContext as CatalogRequestContext;
use sdkwork_appstore_catalog_service::domain::commands::{
    ChartsRetrieveRequest, CollectionRetrieveRequest, CollectionsListRequest, EventRetrieveRequest,
    EventsListRequest, FeaturedListRequest, HomeRetrieveRequest, ListingsSearchRequest,
    RecentlyUpdatedListRequest, RecommendationsListRequest, SearchSuggestionsListRequest,
};
use sdkwork_appstore_catalog_service::ports::repository::CatalogRepositoryPort;
use sdkwork_appstore_catalog_service::{CatalogOperations, CatalogService};
use sdkwork_appstore_compliance_service::context::AppstoreRequestContext as ComplianceRequestContext;
use sdkwork_appstore_compliance_service::domain::commands::UpdateComplianceProfileRequest;
use sdkwork_appstore_compliance_service::{ComplianceOperations, ComplianceRepositoryPort, ComplianceService};
use sdkwork_appstore_library_service::context::AppstoreRequestContext as LibraryRequestContext;
use sdkwork_appstore_library_service::{LibraryOperations, LibraryService};
use sdkwork_appstore_listing_service::context::AppstoreRequestContext as ListingRequestContext;
use sdkwork_appstore_listing_service::domain::commands::{
    AdminListListingsRequest, AdminRetrieveListingRequest, ListDeveloperOtherListingsRequest,
    ListSimilarListingsRequest, PublicRetrieveListingRequest, RetrieveListingEditorialRequest,
    RetrieveListingRequest, UpdateListingRoleGrantsRequest, UpdateListingVisibilityPolicyRequest,
};
use sdkwork_appstore_listing_service::domain::models::ListingId;
use sdkwork_appstore_listing_service::ports::repository::ListingRepositoryPort;
use sdkwork_appstore_listing_service::{ListingOperations, ListingService};
use sdkwork_appstore_moderation_service::context::AppstoreRequestContext as ModerationRequestContext;
use sdkwork_appstore_moderation_service::ModerationRepositoryPort;
use sdkwork_appstore_publisher_service::context::AppstoreRequestContext as PublisherRequestContext;
use sdkwork_appstore_publisher_service::domain::models::{
    PublisherId, PublisherVerification, VerificationStatus, VerificationType,
};
use sdkwork_appstore_publisher_service::PublisherRepositoryPort;
use sdkwork_appstore_release_service::context::AppstoreRequestContext as ReleaseRequestContext;
use sdkwork_appstore_release_service::{
    DownloadGrantFilter, ReleaseListFilter, ReleaseRepositoryPort, ReleaseService,
};
use sdkwork_appstore_release_service::domain::commands::{
    AdminRetireReleaseRequest, AdminUpdateRolloutRequest, ConsumeDownloadGrantRequest,
    CreateAdminDownloadGrantRequest, ListReleaseArtifactsRequest, RetrieveReleaseRequest,
    RevokeDownloadGrantRequest, UpdateReleaseRequest,
};
use sdkwork_appstore_release_service::ReleaseOperations;
use sdkwork_appstore_repository_sqlx::pool::AppstoreSqlxDb;
use sdkwork_appstore_repository_sqlx::repository::catalog_repository::SqlxCatalogRepository;
use sdkwork_appstore_repository_sqlx::repository::compliance_repository::SqlxComplianceRepository;
use sdkwork_appstore_repository_sqlx::repository::library_repository::SqlxLibraryRepository;
use sdkwork_appstore_repository_sqlx::repository::listing_repository::SqlxListingRepository;
use sdkwork_appstore_repository_sqlx::repository::moderation_repository::SqlxModerationRepository;
use sdkwork_appstore_repository_sqlx::repository::publisher_repository::SqlxPublisherRepository;
use sdkwork_appstore_repository_sqlx::repository::release_repository::SqlxReleaseRepository;

const BASELINE_SQL: &str = include_str!(
    "../../../tests/fixtures/database/sqlite/ddl/baseline/sqlite/0001_appstore_baseline.sql"
);
const TENANT: &str = "100001";
const OTHER_TENANT: &str = "100002";
const ADMIN_SCOPE: &str = "appstore.listings.admin";

async fn setup_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    for stmt in BASELINE_SQL.split(';') {
        let stmt = stmt.trim();
        if !stmt.is_empty() {
            sqlx::query(stmt).execute(&pool).await.unwrap();
        }
    }
    pool
}

fn listing_repo(pool: &SqlitePool) -> SqlxListingRepository {
    SqlxListingRepository::new(AppstoreSqlxDb::sqlite(pool.clone()))
}

fn catalog_service(pool: &SqlitePool) -> CatalogService<SqlxCatalogRepository> {
    CatalogService::new(SqlxCatalogRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )))
}

fn listing_service(pool: &SqlitePool) -> ListingService<SqlxListingRepository> {
    ListingService::new(listing_repo(pool))
}

fn library_service(pool: &SqlitePool) -> LibraryService<SqlxLibraryRepository> {
    LibraryService::new(SqlxLibraryRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )))
}

fn admin_ctx(tenant: &str) -> ListingRequestContext {
    ListingRequestContext {
        tenant_id: tenant.to_string(),
        organization_id: "0".to_string(),
        user_id: "admin-user".to_string(),
        request_id: "req-admin".to_string(),
        trace_id: None,
        permission_scopes: vec![ADMIN_SCOPE.to_string()],
        role_codes: Vec::new(),
    }
}

fn consumer_listing_ctx(tenant: &str, user: &str, roles: &[&str]) -> ListingRequestContext {
    ListingRequestContext {
        tenant_id: tenant.to_string(),
        organization_id: "0".to_string(),
        user_id: user.to_string(),
        request_id: "req-consumer".to_string(),
        trace_id: None,
        permission_scopes: Vec::new(),
        role_codes: roles.iter().map(|value| (*value).to_string()).collect(),
    }
}

fn catalog_ctx(tenant: &str, roles: &[&str]) -> CatalogRequestContext {
    CatalogRequestContext {
        tenant_id: tenant.to_string(),
        organization_id: Some("0".to_string()),
        user_id: Some("consumer".to_string()),
        request_id: "req-catalog".to_string(),
        permission_scopes: Vec::new(),
        role_codes: roles.iter().map(|value| (*value).to_string()).collect(),
    }
}

fn library_ctx(tenant: &str, user: &str, roles: &[&str]) -> LibraryRequestContext {
    LibraryRequestContext {
        tenant_id: tenant.to_string(),
        organization_id: "0".to_string(),
        user_id: user.to_string(),
        request_id: "req-library".to_string(),
        trace_id: None,
        permission_scopes: Vec::new(),
        role_codes: roles.iter().map(|value| (*value).to_string()).collect(),
    }
}

async fn seed_publisher(pool: &SqlitePool, tenant: &str) {
    let now = Utc::now().to_rfc3339();
    let publisher_id = format!("publisher-{tenant}");
    sqlx::query(
        r#"INSERT OR IGNORE INTO appstore_publisher (
            id, tenant_id, organization_id, publisher_no, publisher_type, display_name,
            publisher_status, verification_status, contact_snapshot_json,
            profile_snapshot_json, owner_user_id, version, created_at, updated_at
        ) VALUES (?, ?, '0', ?, 'individual', 'Role Visibility Publisher', 'active',
                  'unverified', '{}', '{}', 'publisher-owner', 1, ?, ?)"#,
    )
    .bind(&publisher_id)
    .bind(tenant)
    .bind(format!("PUB-{tenant}"))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn seed_listing(pool: &SqlitePool, tenant: &str, listing_id: &str, slug: &str, status: &str) {
    seed_publisher(pool, tenant).await;
    let now = Utc::now().to_rfc3339();
    let publisher_id = format!("publisher-{tenant}");
    sqlx::query(
        r#"INSERT INTO appstore_application_listing (
            id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key,
            listing_slug, listing_type, pricing_model, listing_status, storefront_visibility,
            review_status, default_locale, content_rating_json, featured_score, download_count,
            rating_count, version, created_at, updated_at
        ) VALUES (?, ?, '0', ?, ?, ?, ?, ?, 'app', 'free', ?, 'visible', 'approved',
                  'en-US', '{}', 0, 0, 0, 1, ?, ?)"#,
    )
    .bind(listing_id)
    .bind(tenant)
    .bind(&publisher_id)
    .bind(format!("LST-{tenant}-{listing_id}"))
    .bind(format!("app-{tenant}-{listing_id}"))
    .bind(format!("appkey-{tenant}-{listing_id}"))
    .bind(slug)
    .bind(status)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn seed_localization(pool: &SqlitePool, tenant: &str, listing_id: &str, display_name: &str) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_application_listing_localization (
            id, tenant_id, organization_id, listing_id, locale, display_name,
            short_description, full_description, created_at, updated_at
        ) VALUES (?, ?, '0', ?, 'en-US', ?, 'short', 'full', ?, ?)"#,
    )
    .bind(format!("loc-{tenant}-{listing_id}"))
    .bind(tenant)
    .bind(listing_id)
    .bind(display_name)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn set_grants(pool: &SqlitePool, tenant: &str, listing_id: &str, roles: &[&str]) {
    let repo = listing_repo(pool);
    let ctx = admin_ctx(tenant);
    let current: (i32,) = sqlx::query_as(
        "SELECT version FROM appstore_application_listing WHERE tenant_id = ? AND id = ?",
    )
    .bind(tenant)
    .bind(listing_id)
    .fetch_one(pool)
    .await
    .unwrap();
    repo.replace_listing_role_grants(
        &ctx,
        &ListingId::new(listing_id),
        current.0,
        &roles
            .iter()
            .map(|value| (*value).to_string())
            .collect::<Vec<_>>(),
    )
    .await
    .unwrap();
}

async fn set_policy(pool: &SqlitePool, tenant: &str, enabled: bool) {
    let repo = listing_repo(pool);
    let ctx = admin_ctx(tenant);
    let current = repo.find_listing_visibility_policy(&ctx).await.unwrap();
    repo.update_listing_visibility_policy(&ctx, current.version, enabled)
        .await
        .unwrap();
}

async fn seed_featured_slot(pool: &SqlitePool, tenant: &str, slot_code: &str, listing_id: &str) {
    let now = Utc::now();
    sqlx::query(
        r#"INSERT INTO appstore_catalog_featured_slot (
            id, tenant_id, slot_code, listing_id, slot_status, audience_scope,
            platform_scope, region_scope_json, starts_at, ends_at, created_at, updated_at
        ) VALUES (?, ?, ?, ?, 'active', 'public', 'ALL', '[]', ?, ?, ?, ?)"#,
    )
    .bind(format!("slot-{slot_code}"))
    .bind(tenant)
    .bind(slot_code)
    .bind(listing_id)
    .bind((now - chrono::Duration::hours(1)).to_rfc3339())
    .bind((now + chrono::Duration::hours(1)).to_rfc3339())
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(pool)
    .await
    .unwrap();
}

async fn seed_chart(pool: &SqlitePool, tenant: &str, listing_ids: &[&str]) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_catalog_chart_snapshot (
            id, tenant_id, chart_code, snapshot_date, locale, platform_scope,
            ranking_json, generated_at, created_at
        ) VALUES ('chart-top', ?, 'top', '2026-12-14', 'en-US', 'ALL', ?, ?, ?)"#,
    )
    .bind(tenant)
    .bind(serde_json::json!(listing_ids).to_string())
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn seed_collection(
    pool: &SqlitePool,
    tenant: &str,
    collection_id: &str,
    code: &str,
    listing_ids: &[&str],
    event: bool,
) {
    let now = Utc::now();
    let starts = if event {
        Some((now - chrono::Duration::hours(1)).to_rfc3339())
    } else {
        None
    };
    let ends = if event {
        Some((now + chrono::Duration::hours(1)).to_rfc3339())
    } else {
        None
    };
    sqlx::query(
        r#"INSERT INTO appstore_catalog_collection (
            id, tenant_id, collection_code, collection_type, collection_status,
            audience_scope, sort_order, starts_at, ends_at, created_at, updated_at
        ) VALUES (?, ?, ?, ?, 'published', 'public', 0, ?, ?, ?, ?)"#,
    )
    .bind(collection_id)
    .bind(tenant)
    .bind(code)
    .bind(if event { "thematic" } else { "editorial" })
    .bind(&starts)
    .bind(&ends)
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(pool)
    .await
    .unwrap();
    for (index, listing_id) in listing_ids.iter().enumerate() {
        sqlx::query(
            r#"INSERT INTO appstore_catalog_collection_item (
                id, tenant_id, collection_id, listing_id, sort_order, highlight_json, created_at
            ) VALUES (?, ?, ?, ?, ?, '{}', ?)"#,
        )
        .bind(format!("ci-{collection_id}-{index}"))
        .bind(tenant)
        .bind(collection_id)
        .bind(listing_id)
        .bind(index as i32)
        .bind(now.to_rfc3339())
        .execute(pool)
        .await
        .unwrap();
    }
}

async fn seed_application(pool: &SqlitePool, tenant: &str, listing_id: &str) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT OR IGNORE INTO appstore_application (
            id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug,
            display_name, default_locale, app_type, runtime_family, runtime_framework,
            app_status, distribution_status, review_status, monetization_mode,
            platforms, created_at, updated_at
        ) VALUES (?, ?, '0', ?, ?, ?, ?, 'Role Visibility App', 'en-US', 'app',
                  'desktop', 'react', 'active', 'active', 'approved', 'FREE',
                  '["windows"]', ?, ?)"#,
    )
    .bind(format!("app-{tenant}-{listing_id}"))
    .bind(tenant)
    .bind(format!("publisher-{tenant}"))
    .bind(format!("AN-{tenant}-{listing_id}"))
    .bind(format!("appkey-{tenant}-{listing_id}"))
    .bind(format!("slug-{tenant}-{listing_id}"))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_application_release (
            id, tenant_id, organization_id, listing_id, release_no, channel_id,
            version_name, version_code, release_status, manifest_snapshot_json,
            version, created_at, updated_at
        ) VALUES (?, ?, '0', ?, ?, 'stable', '1.0.0', '1', 'published', '{}', 1, ?, ?)"#,
    )
    .bind(format!("release-{tenant}-{listing_id}"))
    .bind(tenant)
    .bind(listing_id)
    .bind(format!("REL-{tenant}-{listing_id}"))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        r#"INSERT INTO appstore_application_release_artifact (
            id, tenant_id, organization_id, release_id, artifact_no, platform, architecture,
            package_format, artifact_status, drive_node_id, file_size_bytes, content_type,
            checksum_sha256, created_at, updated_at
        ) VALUES (?, ?, '0', ?, ?, 'windows', 'x86_64', 'msi', 'verified', 'drive-node-1',
                  '1024', 'application/octet-stream', 'checksum-1', ?, ?)"#,
    )
    .bind(format!("artifact-{tenant}-{listing_id}"))
    .bind(tenant)
    .bind(format!("release-{tenant}-{listing_id}"))
    .bind(format!("ART-{tenant}-{listing_id}"))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

fn ids(items: &[sdkwork_appstore_catalog_service::domain::models::ListingSummary]) -> Vec<String> {
    items.iter().map(|item| item.id.clone()).collect()
}

// ---------------------------------------------------------------------------
// Policy + grant management
// ---------------------------------------------------------------------------

#[tokio::test]
async fn policy_defaults_to_disabled_version_one_and_bumps_with_conflict() {
    let pool = setup_db().await;
    let repo = listing_repo(&pool);
    let ctx = admin_ctx(TENANT);

    let default_policy = repo.find_listing_visibility_policy(&ctx).await.unwrap();
    assert!(!default_policy.role_restriction_enabled);
    assert_eq!(default_policy.version, 1);
    let wire = serde_json::to_value(&default_policy).unwrap();
    assert_eq!(
        wire["version"], "1",
        "int64 version crosses the wire as a string"
    );

    let updated = repo
        .update_listing_visibility_policy(&ctx, 1, true)
        .await
        .unwrap();
    assert!(updated.role_restriction_enabled);
    assert_eq!(updated.version, 2);
    assert_eq!(updated.updated_by, "admin-user");
    assert!(!updated.updated_at.is_empty());

    let stale = repo
        .update_listing_visibility_policy(&ctx, 1, false)
        .await
        .unwrap_err();
    assert!(matches!(
        stale,
        sdkwork_appstore_listing_service::error::AppstoreServiceError::Conflict(_)
    ));
    let still = repo.find_listing_visibility_policy(&ctx).await.unwrap();
    assert_eq!(still.version, 2);
    assert!(still.role_restriction_enabled);

    let third = repo
        .update_listing_visibility_policy(&ctx, 2, false)
        .await
        .unwrap();
    assert_eq!(third.version, 3);
    assert!(!third.role_restriction_enabled);

    let service = listing_service(&pool);
    let policy = service
        .retrieve_visibility_policy(&ctx)
        .await
        .unwrap()
        .policy;
    assert_eq!(policy.version, 3);
    let changed = service
        .update_visibility_policy(&ctx, UpdateListingVisibilityPolicyRequest::new(true, 3))
        .await
        .unwrap()
        .policy;
    assert_eq!(changed.version, 4);
}

#[tokio::test]
async fn grant_replacement_and_marker_share_one_transaction() {
    let pool = setup_db().await;
    seed_listing(&pool, TENANT, "listing-a", "listing-a", "active").await;
    let repo = listing_repo(&pool);
    let ctx = admin_ctx(TENANT);
    let listing_id = ListingId::new("listing-a");

    repo.replace_listing_role_grants(
        &ctx,
        &listing_id,
        1,
        &["org_finance".to_string(), "org_admin".to_string()],
    )
    .await
    .unwrap();
    let state: (i32, bool) = sqlx::query_as(
        "SELECT version, role_restricted FROM appstore_application_listing WHERE tenant_id = ? AND id = ?",
    )
    .bind(TENANT)
    .bind("listing-a")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(state, (2, true));
    let grants = repo
        .find_listing_role_grants(&ctx, &["listing-a".to_string()])
        .await
        .unwrap();
    assert_eq!(
        grants.get("listing-a").unwrap(),
        &vec!["org_admin".to_string(), "org_finance".to_string()]
    );
    // Policy off: grants are stored but ignored even for a role-less viewer.
    let listing = repo
        .find_listing_by_id(&ctx, &listing_id)
        .await
        .unwrap()
        .unwrap();
    assert!(repo
        .listing_role_visibility_allows(&ctx, &listing)
        .await
        .unwrap());

    // Replace, not append.
    repo.replace_listing_role_grants(&ctx, &listing_id, 2, &["org_admin".to_string()])
        .await
        .unwrap();
    let grants = repo
        .find_listing_role_grants(&ctx, &["listing-a".to_string()])
        .await
        .unwrap();
    assert_eq!(
        grants.get("listing-a").unwrap(),
        &vec!["org_admin".to_string()]
    );

    // Stale version must not change either the marker, the grants, or the version.
    let conflict = repo
        .replace_listing_role_grants(&ctx, &listing_id, 2, &["org_finance".to_string()])
        .await
        .unwrap_err();
    assert!(matches!(
        conflict,
        sdkwork_appstore_listing_service::error::AppstoreServiceError::Conflict(_)
    ));
    let state: (i32, bool) = sqlx::query_as(
        "SELECT version, role_restricted FROM appstore_application_listing WHERE tenant_id = ? AND id = ?",
    )
    .bind(TENANT)
    .bind("listing-a")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(state, (3, true));

    // A bad grant fails the insert after the UPDATE: the whole unit rolls back.
    let invalid = repo
        .replace_listing_role_grants(&ctx, &listing_id, 3, &["Bad Role".to_string()])
        .await
        .unwrap_err();
    assert!(matches!(
        invalid,
        sdkwork_appstore_listing_service::error::AppstoreServiceError::Internal(_)
    ));
    let state: (i32, bool) = sqlx::query_as(
        "SELECT version, role_restricted FROM appstore_application_listing WHERE tenant_id = ? AND id = ?",
    )
    .bind(TENANT)
    .bind("listing-a")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        state,
        (3, true),
        "failed replacement rolls back the marker and version"
    );

    // Empty array clears every grant and opens the listing again.
    repo.replace_listing_role_grants(&ctx, &listing_id, 3, &[])
        .await
        .unwrap();
    let state: (i32, bool) = sqlx::query_as(
        "SELECT version, role_restricted FROM appstore_application_listing WHERE tenant_id = ? AND id = ?",
    )
    .bind(TENANT)
    .bind("listing-a")
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(state, (4, false));
    assert!(repo
        .find_listing_role_grants(&ctx, &["listing-a".to_string()])
        .await
        .unwrap()
        .is_empty());
    // Policy on + cleared grants: the listing is open to every role again.
    set_policy(&pool, TENANT, true).await;
    let listing = repo
        .find_listing_by_id(&ctx, &listing_id)
        .await
        .unwrap()
        .unwrap();
    assert!(repo
        .listing_role_visibility_allows(&ctx, &listing)
        .await
        .unwrap());
}

#[tokio::test]
async fn admin_projection_returns_all_listings_and_allowed_role_codes() {
    let pool = setup_db().await;
    seed_listing(&pool, TENANT, "open", "open", "active").await;
    seed_listing(&pool, TENANT, "restricted", "restricted", "active").await;
    set_grants(&pool, TENANT, "restricted", &["org_finance"]).await;
    set_policy(&pool, TENANT, true).await;

    let service = listing_service(&pool);
    let ctx = admin_ctx(TENANT);
    let page = service
        .admin_list_listings(&ctx, AdminListListingsRequest::new())
        .await
        .unwrap();
    assert_eq!(
        page.listings.len(),
        2,
        "operators keep the complete inventory"
    );
    let restricted = page
        .listings
        .iter()
        .find(|record| record.listing.id.as_str() == "restricted")
        .unwrap();
    assert_eq!(
        restricted.allowed_role_codes,
        vec!["org_finance".to_string()]
    );
    let open = page
        .listings
        .iter()
        .find(|record| record.listing.id.as_str() == "open")
        .unwrap();
    assert!(open.allowed_role_codes.is_empty());

    let detail = service
        .admin_retrieve_listing(&ctx, AdminRetrieveListingRequest::new("restricted"))
        .await
        .unwrap();
    assert_eq!(
        detail.listing.unwrap().allowed_role_codes,
        vec!["org_finance".to_string()]
    );

    let updated = service
        .update_listing_role_grants(
            &ctx,
            UpdateListingRoleGrantsRequest::new(
                "restricted",
                vec![
                    " Org_Auditor ".to_string(),
                    "ORG_FINANCE".to_string(),
                    "org_finance".to_string(),
                ],
                2,
            ),
        )
        .await
        .unwrap();
    assert_eq!(
        updated.allowed_role_codes,
        vec!["org_auditor".to_string(), "org_finance".to_string()]
    );
    assert_eq!(updated.listing.version, 3);

    let limit_error = service
        .update_listing_role_grants(
            &ctx,
            UpdateListingRoleGrantsRequest::new(
                "restricted",
                (0..65).map(|index| format!("role_{index}")).collect(),
                3,
            ),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        limit_error,
        sdkwork_appstore_listing_service::error::AppstoreServiceError::ValidationFailed(_)
    ));
}

// ---------------------------------------------------------------------------
// Consumer catalog surfaces
// ---------------------------------------------------------------------------

#[tokio::test]
async fn catalog_surfaces_filter_by_server_roles_before_paging() {
    let pool = setup_db().await;
    seed_listing(&pool, TENANT, "open", "open", "active").await;
    seed_listing(&pool, TENANT, "restricted", "restricted", "active").await;
    seed_listing(&pool, TENANT, "leak", "leak", "active").await;
    seed_listing(&pool, OTHER_TENANT, "foreign", "foreign", "active").await;
    seed_localization(&pool, TENANT, "open", "App Open").await;
    seed_localization(&pool, TENANT, "restricted", "App Restricted").await;
    seed_localization(&pool, TENANT, "leak", "App Leak").await;
    set_grants(&pool, TENANT, "restricted", &["org_finance"]).await;
    set_grants(&pool, TENANT, "leak", &["org_admin"]).await;
    // Same listing id, different tenant: must never widen the viewer's match.
    sqlx::query(
        "INSERT INTO appstore_listing_visibility_grant (tenant_id, listing_id, role_code, created_at) \
         VALUES (?, 'leak', 'org_finance', ?)",
    )
    .bind(OTHER_TENANT)
    .bind(Utc::now().to_rfc3339())
    .execute(&pool)
    .await
    .unwrap();
    // Policy off: stored grants are ignored and every published row is visible.
    let off_service = catalog_service(&pool);
    let mut off_request = ListingsSearchRequest::new();
    off_request.page_size = Some(200);
    let off = off_service
        .listings_search(&catalog_ctx(TENANT, &[]), off_request)
        .await
        .unwrap();
    let off_ids = ids(&off.listings);
    assert!(off_ids.contains(&"restricted".to_string()));
    assert!(off_ids.contains(&"leak".to_string()));
    set_policy(&pool, TENANT, true).await;

    seed_featured_slot(&pool, TENANT, "slot-open", "open").await;
    seed_featured_slot(&pool, TENANT, "slot-restricted", "restricted").await;
    seed_featured_slot(&pool, TENANT, "slot-leak", "leak").await;
    seed_chart(&pool, TENANT, &["restricted", "leak", "open"]).await;
    seed_collection(
        &pool,
        TENANT,
        "col-main",
        "main",
        &["restricted", "open"],
        false,
    )
    .await;
    seed_collection(
        &pool,
        TENANT,
        "col-hidden",
        "hidden",
        &["restricted"],
        false,
    )
    .await;
    seed_collection(
        &pool,
        TENANT,
        "evt-main",
        "evt-main",
        &["restricted", "open"],
        true,
    )
    .await;
    seed_collection(
        &pool,
        TENANT,
        "evt-hidden",
        "evt-hidden",
        &["restricted"],
        true,
    )
    .await;

    let service = catalog_service(&pool);
    let none = catalog_ctx(TENANT, &[]);
    let finance = catalog_ctx(TENANT, &["org_finance"]);
    let finance_mixed_case = catalog_ctx(TENANT, &[" Org_Finance "]);
    let admin_role = catalog_ctx(TENANT, &["org_admin"]);

    // Search: no roles => only the open listing; matching => open + granted.
    let mut request = ListingsSearchRequest::new();
    request.page_size = Some(1);
    let first = service
        .listings_search(&none, request.clone())
        .await
        .unwrap();
    assert_eq!(ids(&first.listings), vec!["open"]);
    assert!(!first.has_more);
    assert!(first.next_cursor.is_none());

    let finance_first = service
        .listings_search(&finance, request.clone())
        .await
        .unwrap();
    assert_eq!(ids(&finance_first.listings), vec!["open"]);
    assert!(finance_first.has_more);
    let mut second = request.clone();
    second.cursor = finance_first.next_cursor.clone();
    let finance_second = service.listings_search(&finance, second).await.unwrap();
    assert_eq!(ids(&finance_second.listings), vec!["restricted"]);
    assert!(!finance_second.has_more);
    let mixed_search = service
        .listings_search(
            &finance_mixed_case,
            ListingsSearchRequest::new().with_page_size(200),
        )
        .await
        .unwrap();
    assert!(ids(&mixed_search.listings).contains(&"restricted".to_string()));

    let admin_search = service
        .listings_search(&admin_role, ListingsSearchRequest::new())
        .await
        .unwrap();
    assert_eq!(ids(&admin_search.listings), vec!["leak", "open"]);

    // Cross-tenant: foreign listing and a foreign grant row are invisible.
    let mut all = ListingsSearchRequest::new();
    all.page_size = Some(200);
    let finance_all = service
        .listings_search(&finance, all.clone())
        .await
        .unwrap();
    assert!(!ids(&finance_all.listings).contains(&"foreign".to_string()));
    assert!(!ids(&finance_all.listings).contains(&"leak".to_string()));

    // Recently updated uses the same filtered set; suggestions hide the name.
    let recent = service
        .recently_updated_list(&none, RecentlyUpdatedListRequest::new())
        .await
        .unwrap();
    assert_eq!(ids(&recent.listings), vec!["open"]);
    let suggestion = SearchSuggestionsListRequest::new("App");
    let suggestions_none = service
        .search_suggestions_list(&none, suggestion.clone())
        .await
        .unwrap();
    assert!(suggestions_none
        .suggestions
        .iter()
        .all(|item| item.listing_id.as_deref() == Some("open")));
    let suggestions_finance = service
        .search_suggestions_list(&finance, suggestion)
        .await
        .unwrap();
    assert_eq!(
        suggestions_finance
            .suggestions
            .iter()
            .filter_map(|item| item.listing_id.as_deref())
            .collect::<Vec<_>>(),
        vec!["open", "restricted"]
    );

    // Featured / home / charts.
    let featured_none = service
        .featured_list(&none, FeaturedListRequest::new())
        .await
        .unwrap();
    assert_eq!(
        featured_none
            .slots
            .iter()
            .map(|slot| slot.listing_id.as_str())
            .collect::<Vec<_>>(),
        vec!["open"]
    );
    let featured_finance = service
        .featured_list(&finance, FeaturedListRequest::new())
        .await
        .unwrap();
    let finance_slots: Vec<&str> = featured_finance
        .slots
        .iter()
        .map(|slot| slot.listing_id.as_str())
        .collect();
    assert!(finance_slots.contains(&"open"));
    assert!(finance_slots.contains(&"restricted"));
    assert!(!finance_slots.contains(&"leak"));

    let home_none = service
        .home_retrieve(&none, HomeRetrieveRequest::new())
        .await
        .unwrap();
    assert!(home_none
        .featured_slots
        .iter()
        .all(|slot| slot.listing_id == "open"));
    assert_eq!(home_none.charts[0].ranking, serde_json::json!(["open"]));
    assert!(home_none
        .collections
        .iter()
        .all(|collection| collection.id.as_str() != "col-hidden"));

    let chart_none = service
        .charts_retrieve(&none, ChartsRetrieveRequest::new("top"))
        .await
        .unwrap()
        .chart
        .unwrap();
    assert_eq!(chart_none.ranking, serde_json::json!(["open"]));
    let chart_finance = service
        .charts_retrieve(&finance, ChartsRetrieveRequest::new("top"))
        .await
        .unwrap()
        .chart
        .unwrap();
    assert_eq!(
        chart_finance.ranking,
        serde_json::json!(["restricted", "open"])
    );

    // Collections and events: members filtered; all-hidden shelves disappear.
    let collections_none = service
        .collections_list(&none, CollectionsListRequest::new())
        .await
        .unwrap();
    assert!(collections_none
        .collections
        .iter()
        .all(|entry| entry.collection.id.as_str() != "col-hidden"));
    let main = collections_none
        .collections
        .iter()
        .find(|entry| entry.collection.id.as_str() == "col-main")
        .unwrap();
    assert_eq!(main.items.len(), 1);
    assert_eq!(main.items[0].listing_id, "open");
    let hidden = service
        .collection_retrieve(&none, CollectionRetrieveRequest::new("col-hidden"))
        .await
        .unwrap();
    assert!(hidden.collection.is_none());
    let hidden_finance = service
        .collection_retrieve(&finance, CollectionRetrieveRequest::new("col-hidden"))
        .await
        .unwrap();
    assert_eq!(
        hidden_finance.collection.unwrap().items[0].listing_id,
        "restricted"
    );

    let events_none = service
        .events_list(&none, EventsListRequest::new())
        .await
        .unwrap();
    assert!(events_none
        .events
        .iter()
        .all(|entry| entry.collection.id.as_str() != "evt-hidden"));
    let evt_hidden = service
        .event_retrieve(&none, EventRetrieveRequest::new("evt-hidden"))
        .await
        .unwrap();
    assert!(evt_hidden.event.is_none());
    let evt_hidden_finance = service
        .event_retrieve(&finance, EventRetrieveRequest::new("evt-hidden"))
        .await
        .unwrap();
    assert!(evt_hidden_finance.event.is_some());

    // Recommendations must filter before slicing: hidden ranking entries do not
    // produce short pages or a dishonest hasMore.
    let mut rec = RecommendationsListRequest::new();
    rec.page_size = Some(1);
    let rec_none = service
        .recommendations_list(&none, rec.clone())
        .await
        .unwrap();
    assert_eq!(ids(&rec_none.listings), vec!["open"]);
    assert!(!rec_none.has_more);
    let rec_finance = service.recommendations_list(&finance, rec).await.unwrap();
    assert_eq!(ids(&rec_finance.listings).len(), 1);
    assert!(rec_finance.has_more);
}

#[tokio::test]
async fn listing_read_surfaces_hide_role_restricted_rows_as_not_found() {
    let pool = setup_db().await;
    seed_listing(&pool, TENANT, "alpha", "alpha", "active").await;
    seed_listing(&pool, TENANT, "beta", "beta", "active").await;
    seed_listing(&pool, TENANT, "gamma", "gamma", "active").await;
    sqlx::query(
        "UPDATE appstore_application_listing SET primary_category_id = 'cat-1' \
         WHERE tenant_id = ? AND id IN ('alpha', 'beta', 'gamma')",
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .unwrap();
    set_grants(&pool, TENANT, "alpha", &["org_finance"]).await;
    set_grants(&pool, TENANT, "gamma", &["org_admin"]).await;
    set_policy(&pool, TENANT, true).await;

    let service = listing_service(&pool);
    let none = consumer_listing_ctx(TENANT, "user-none", &[]);
    let finance = consumer_listing_ctx(TENANT, "user-finance", &["org_finance"]);
    let admin = admin_ctx(TENANT);

    let hidden = service
        .retrieve_listing(&none, RetrieveListingRequest::new("alpha"))
        .await;
    assert!(matches!(
        hidden,
        Err(sdkwork_appstore_listing_service::error::AppstoreServiceError::NotFound(_))
    ));
    assert!(service
        .retrieve_listing(&finance, RetrieveListingRequest::new("alpha"))
        .await
        .unwrap()
        .listing
        .is_some());
    assert!(
        service
            .retrieve_listing(&admin, RetrieveListingRequest::new("alpha"))
            .await
            .unwrap()
            .listing
            .is_some(),
        "operator view is not hidden by the consumer policy"
    );

    // Public slug read: missing and role-hidden are the same not-found result.
    assert!(service
        .public_retrieve_listing(&none, PublicRetrieveListingRequest::new("alpha"))
        .await
        .unwrap()
        .listing
        .is_none());
    assert!(service
        .public_retrieve_listing(&finance, PublicRetrieveListingRequest::new("alpha"))
        .await
        .unwrap()
        .listing
        .is_some());

    // Seed hidden => not-found; candidate role-hidden rows filtered too.
    assert!(service
        .list_similar_listings(&none, ListSimilarListingsRequest::new("alpha"))
        .await
        .is_err());
    let similar_none = service
        .list_similar_listings(&none, ListSimilarListingsRequest::new("beta"))
        .await
        .unwrap();
    assert!(similar_none.listings.is_empty());
    let similar_finance = service
        .list_similar_listings(&finance, ListSimilarListingsRequest::new("alpha"))
        .await
        .unwrap();
    assert_eq!(
        similar_finance
            .listings
            .iter()
            .map(|listing| listing.id.as_str())
            .collect::<Vec<_>>(),
        vec!["beta"]
    );

    let developer_none = service
        .list_developer_other_listings(&none, ListDeveloperOtherListingsRequest::new("beta"))
        .await
        .unwrap();
    assert!(developer_none.listings.is_empty());
    let developer_finance = service
        .list_developer_other_listings(&finance, ListDeveloperOtherListingsRequest::new("alpha"))
        .await
        .unwrap();
    assert_eq!(
        developer_finance
            .listings
            .iter()
            .map(|listing| listing.id.as_str())
            .collect::<Vec<_>>(),
        vec!["beta"]
    );

    assert!(service
        .retrieve_listing_editorial(&none, RetrieveListingEditorialRequest::new("alpha"))
        .await
        .is_err());
    assert!(service
        .retrieve_listing_editorial(&finance, RetrieveListingEditorialRequest::new("alpha"))
        .await
        .unwrap()
        .editorial
        .is_some());
}

#[tokio::test]
async fn install_and_download_gates_use_roles_but_library_history_stays() {
    let pool = setup_db().await;
    seed_listing(&pool, TENANT, "open", "open", "active").await;
    seed_listing(&pool, TENANT, "restricted", "restricted", "active").await;
    seed_application(&pool, TENANT, "open").await;
    seed_application(&pool, TENANT, "restricted").await;
    set_grants(&pool, TENANT, "restricted", &["org_finance"]).await;

    let service = library_service(&pool);
    // Policy off: grants are ignored, so a role-less user can install.
    service
        .library_install(
            &library_ctx(TENANT, "history-user", &[]),
            sdkwork_appstore_library_service::LibraryInstallRequest::new("restricted", "windows"),
        )
        .await
        .unwrap();

    set_policy(&pool, TENANT, true).await;

    // Existing history is personal data, not a catalog listing: still listed.
    let history = service
        .library_items_list(
            &library_ctx(TENANT, "history-user", &[]),
            sdkwork_appstore_library_service::ListLibraryItemsRequest::new(),
        )
        .await
        .unwrap();
    assert_eq!(history.items.len(), 1);
    assert_eq!(history.items[0].listing_id, "restricted");

    // New install by a role-less caller is hidden as not-found.
    let denied = service
        .library_install(
            &library_ctx(TENANT, "new-comer", &[]),
            sdkwork_appstore_library_service::LibraryInstallRequest::new("restricted", "windows"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        denied,
        sdkwork_appstore_library_service::error::AppstoreServiceError::NotFound(_)
    ));
    let installed: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM appstore_user_library_item WHERE user_id = 'new-comer'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(installed, 0);

    // A caller holding the granted IAM role can install and mint a download grant.
    let finance = library_ctx(TENANT, "finance-user", &["org_finance"]);
    service
        .library_install(
            &finance,
            sdkwork_appstore_library_service::LibraryInstallRequest::new("restricted", "windows"),
        )
        .await
        .unwrap();
    let artifact_id = format!("artifact-{TENANT}-restricted");
    let grant_denied = service
        .download_grants_create(
            &library_ctx(TENANT, "new-comer", &[]),
            sdkwork_appstore_library_service::CreateDownloadGrantRequest::new(&artifact_id),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        grant_denied,
        sdkwork_appstore_library_service::error::AppstoreServiceError::NotFound(_)
    ));
    let grant = service
        .download_grants_create(
            &finance,
            sdkwork_appstore_library_service::CreateDownloadGrantRequest::new(&artifact_id),
        )
        .await
        .unwrap();
    assert_eq!(grant.grant.listing_id, "restricted");

    // Cross-tenant caller cannot match the grant row of another tenant.
    let foreign = library_ctx(OTHER_TENANT, "finance-user", &["org_finance"]);
    let foreign_install = service
        .library_install(
            &foreign,
            sdkwork_appstore_library_service::LibraryInstallRequest::new("restricted", "windows"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        foreign_install,
        sdkwork_appstore_library_service::error::AppstoreServiceError::NotFound(_)
    ));
}

#[tokio::test]
async fn publisher_membership_and_publisher_listings_require_the_active_organization() {
    let pool = setup_db().await;
    seed_listing(&pool, TENANT, "org-listing", "org-listing-slug", "active").await;
    let repository = listing_repo(&pool);
    let publisher_id = format!("publisher-{TENANT}");

    let mut owner = admin_ctx(TENANT);
    owner.organization_id = "0".to_string();
    owner.user_id = "publisher-owner".to_string();
    owner.permission_scopes.clear();
    assert_eq!(
        repository
            .find_publisher_member_role(&owner, &publisher_id, "publisher-owner")
            .await
            .expect("owner membership query")
            .as_deref(),
        Some("owner")
    );
    assert_eq!(
        repository
            .find_listings_by_publisher(&owner, &publisher_id, None, 20)
            .await
            .expect("owner listings")
            .len(),
        1
    );
    assert!(repository
        .find_listing_by_app_id(&owner, &format!("app-{TENANT}-org-listing"))
        .await
        .expect("app id lookup")
        .is_some());

    let mut foreign = owner.clone();
    foreign.organization_id = "other-org".to_string();
    assert!(repository
        .find_publisher_member_role(&foreign, &publisher_id, "publisher-owner")
        .await
        .expect("foreign membership query")
        .is_none());
    assert!(repository
        .find_listings_by_publisher(&foreign, &publisher_id, None, 20)
        .await
        .expect("foreign publisher listings")
        .is_empty());
    assert!(repository
        .find_listing_by_app_id(&foreign, &format!("app-{TENANT}-org-listing"))
        .await
        .expect("foreign app id lookup")
        .is_none());

    let listing_service = listing_service(&pool);
    let owning_admin = admin_ctx(TENANT);
    let updated = listing_service
        .update_listing_role_grants(
            &owning_admin,
            UpdateListingRoleGrantsRequest::new("org-listing", vec!["org_finance".to_string()], 1),
        )
        .await
        .expect("owning organization admin updates role grants");
    assert_eq!(updated.listing.version, 2);
    let mut foreign_admin = admin_ctx(TENANT);
    foreign_admin.organization_id = "other-org".to_string();
    let denied = listing_service
        .update_listing_role_grants(
            &foreign_admin,
            UpdateListingRoleGrantsRequest::new("org-listing", vec!["org_admin".to_string()], 2),
        )
        .await
        .expect_err("foreign organization admin cannot replace role grants");
    assert!(matches!(
        denied,
        sdkwork_appstore_listing_service::AppstoreServiceError::NotFound(_)
    ));
    let grants = repository
        .find_listing_role_grants(&owning_admin, &["org-listing".to_string()])
        .await
        .expect("read grants after denied foreign write");
    assert_eq!(
        grants.get("org-listing").map(Vec::as_slice),
        Some(["org_finance".to_string()].as_slice())
    );
    let policy_read = listing_service
        .retrieve_visibility_policy(&foreign_admin)
        .await
        .expect_err("organization login cannot interpret the tenant-shared visibility policy");
    assert!(matches!(
        policy_read,
        sdkwork_appstore_listing_service::AppstoreServiceError::PermissionDenied(_)
    ));
    let policy_write = listing_service
        .update_visibility_policy(
            &foreign_admin,
            UpdateListingVisibilityPolicyRequest::new(false, 1),
        )
        .await
        .expect_err("organization login cannot mutate the tenant-shared visibility policy");
    assert!(matches!(
        policy_write,
        sdkwork_appstore_listing_service::AppstoreServiceError::PermissionDenied(_)
    ));

    let catalog_repository = SqlxCatalogRepository::new(AppstoreSqlxDb::sqlite(pool.clone()));
    let catalog_owner = CatalogRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: Some("0".to_string()),
        user_id: Some("publisher-owner".to_string()),
        request_id: "publisher-owner-scope".to_string(),
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    };
    assert_eq!(
        catalog_repository
            .find_publisher_id_by_owner(&catalog_owner, "publisher-owner")
            .await
            .expect("owner publisher lookup")
            .as_deref(),
        Some(publisher_id.as_str())
    );
    let catalog_foreign = CatalogRequestContext {
        organization_id: Some("other-org".to_string()),
        ..catalog_owner
    };
    assert!(catalog_repository
        .find_publisher_id_by_owner(&catalog_foreign, "publisher-owner")
        .await
        .expect("foreign owner publisher lookup")
        .is_none());

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_publisher_member (
            id, tenant_id, organization_id, publisher_id, user_id, member_role,
            member_status, created_at, updated_at
        ) VALUES ('publisher-member-org', ?, '0', ?, 'publisher-member', 'admin', 'active', ?, ?)"#,
    )
    .bind(TENANT)
    .bind(&publisher_id)
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .expect("seed active publisher member");
    let catalog_member = CatalogRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: Some("0".to_string()),
        user_id: Some("publisher-member".to_string()),
        request_id: "publisher-member-scope".to_string(),
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    };
    assert_eq!(
        catalog_repository
            .find_publisher_id_by_member(&catalog_member, "publisher-member")
            .await
            .expect("member publisher lookup")
            .as_deref(),
        Some(publisher_id.as_str())
    );
    let mut member_listing = owner.clone();
    member_listing.user_id = "publisher-member".to_string();
    assert_eq!(
        repository
            .find_publisher_member_role(&member_listing, &publisher_id, "publisher-member")
            .await
            .expect("member role lookup")
            .as_deref(),
        Some("admin")
    );
    let catalog_member_foreign = CatalogRequestContext {
        organization_id: Some("other-org".to_string()),
        ..catalog_member
    };
    assert!(catalog_repository
        .find_publisher_id_by_member(&catalog_member_foreign, "publisher-member")
        .await
        .expect("foreign member publisher lookup")
        .is_none());

    let publisher_repository =
        SqlxPublisherRepository::new(AppstoreSqlxDb::sqlite(pool.clone()));
    let publisher_member_ctx = PublisherRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: "0".to_string(),
        user_id: "publisher-member".to_string(),
        request_id: "publisher-member-repository".to_string(),
        trace_id: None,
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    };
    let publisher_key = PublisherId::new(publisher_id.clone());
    assert_eq!(
        publisher_repository
            .find_publisher_by_id(&publisher_member_ctx, &publisher_key)
            .await
            .expect("owning organization publisher by id")
            .map(|publisher| publisher.id.0),
        Some(publisher_id.clone())
    );
    assert_eq!(
        publisher_repository
            .find_publisher_by_owner(&publisher_member_ctx, "publisher-owner")
            .await
            .expect("owning organization publisher by owner")
            .map(|publisher| publisher.id.0),
        Some(publisher_id.clone())
    );
    assert_eq!(
        publisher_repository
            .find_publisher_by_organization(&publisher_member_ctx, "0")
            .await
            .expect("owning organization publisher by organization")
            .map(|publisher| publisher.id.0),
        Some(publisher_id.clone())
    );
    assert_eq!(
        publisher_repository
            .list_publishers(&publisher_member_ctx, None, 20)
            .await
            .expect("owning organization publisher page")
            .len(),
        1
    );
    assert_eq!(
        publisher_repository
            .find_publisher_by_member(&publisher_member_ctx, "publisher-member")
            .await
            .expect("owning organization publisher by member")
            .map(|publisher| publisher.id.0),
        Some(publisher_id.clone())
    );
    assert_eq!(
        publisher_repository
            .find_members_by_publisher(&publisher_member_ctx, &publisher_key, None, 20)
            .await
            .expect("owning organization members")
            .len(),
        1
    );
    assert_eq!(
        publisher_repository
            .find_members_by_publisher(&publisher_member_ctx, &publisher_key, Some("aaa"), 20)
            .await
            .expect("owning organization cursor members")
            .len(),
        1
    );
    assert!(publisher_repository
        .find_member_by_user(&publisher_member_ctx, &publisher_key, "publisher-member")
        .await
        .expect("owning organization member lookup")
        .is_some());
    let now = Utc::now();
    let verification = PublisherVerification {
        id: "verification-org".to_string(),
        tenant_id: TENANT.to_string(),
        organization_id: "0".to_string(),
        publisher_id: publisher_key.clone(),
        verification_type: VerificationType::Identity,
        verification_status: VerificationStatus::Pending,
        credential_snapshot: serde_json::json!({"document": "original"}),
        evidence_media_resource_id: None,
        reviewed_by: None,
        reviewed_at: None,
        expires_at: None,
        created_at: now,
        updated_at: now,
    };
    publisher_repository
        .insert_verification(&publisher_member_ctx, &verification)
        .await
        .expect("owner inserts verification");
    assert_eq!(
        publisher_repository
            .find_verification(
                &publisher_member_ctx,
                &publisher_key,
                &VerificationType::Identity,
            )
            .await
            .expect("owner verification lookup")
            .map(|record| record.verification_status),
        Some(VerificationStatus::Pending)
    );
    let mut verified = verification.clone();
    verified.verification_status = VerificationStatus::Verified;
    verified.reviewed_by = Some("reviewer".to_string());
    publisher_repository
        .update_verification(&publisher_member_ctx, &verified)
        .await
        .expect("owner updates verification");
    let publisher_member_foreign = PublisherRequestContext {
        organization_id: "other-org".to_string(),
        ..publisher_member_ctx.clone()
    };
    assert!(publisher_repository
        .find_verification(
            &publisher_member_foreign,
            &publisher_key,
            &VerificationType::Identity,
        )
        .await
        .expect("foreign verification lookup")
        .is_none());
    let mut foreign_write = verified.clone();
    foreign_write.verification_status = VerificationStatus::Rejected;
    let denied = publisher_repository
        .update_verification(&publisher_member_foreign, &foreign_write)
        .await
        .expect_err("foreign verification update must not succeed");
    assert!(matches!(
        denied,
        sdkwork_appstore_publisher_service::error::AppstoreServiceError::NotFound(_)
    ));
    assert_eq!(
        publisher_repository
            .find_verification(
                &publisher_member_ctx,
                &publisher_key,
                &VerificationType::Identity,
            )
            .await
            .expect("owner verification after denied foreign write")
            .map(|record| record.verification_status),
        Some(VerificationStatus::Verified)
    );
    assert!(publisher_repository
        .find_publisher_by_id(&publisher_member_foreign, &publisher_key)
        .await
        .expect("foreign publisher by id")
        .is_none());
    assert!(publisher_repository
        .find_publisher_by_owner(&publisher_member_foreign, "publisher-owner")
        .await
        .expect("foreign publisher by owner")
        .is_none());
    assert!(publisher_repository
        .find_publisher_by_organization(&publisher_member_foreign, "0")
        .await
        .expect("foreign publisher by organization")
        .is_none());
    assert!(publisher_repository
        .list_publishers(&publisher_member_foreign, None, 20)
        .await
        .expect("foreign publisher page")
        .is_empty());
    sqlx::query(
        r#"INSERT INTO appstore_publisher (
            id, tenant_id, organization_id, publisher_no, publisher_type, display_name,
            publisher_status, verification_status, contact_snapshot_json,
            profile_snapshot_json, owner_user_id, version, created_at, updated_at
        ) VALUES ('publisher-org-next', ?, '0', 'PUB-ORG-NEXT', 'individual', 'Older Publisher',
                  'active', 'unverified', '{}', '{}', 'publisher-owner-two', 1,
                  '2020-01-01T00:00:00Z', '2020-01-01T00:00:00Z')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed second owning-organization publisher");
    let next = publisher_repository
        .list_publishers(&publisher_member_ctx, Some(&publisher_id), 20)
        .await
        .expect("owning organization cursor publisher page");
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].id.0, "publisher-org-next");
    assert!(publisher_repository
        .list_publishers(&publisher_member_foreign, Some(&publisher_id), 20)
        .await
        .expect("foreign cursor publisher page")
        .is_empty());
    assert!(publisher_repository
        .find_publisher_by_member(&publisher_member_foreign, "publisher-member")
        .await
        .expect("foreign publisher by member")
        .is_none());
    assert!(publisher_repository
        .find_members_by_publisher(&publisher_member_foreign, &publisher_key, None, 20)
        .await
        .expect("foreign members")
        .is_empty());
    assert!(publisher_repository
        .find_members_by_publisher(&publisher_member_foreign, &publisher_key, Some("aaa"), 20)
        .await
        .expect("foreign cursor members")
        .is_empty());
    assert!(publisher_repository
        .find_member_by_user(&publisher_member_foreign, &publisher_key, "publisher-member")
        .await
        .expect("foreign member lookup")
        .is_none());
    let foreign_member_listing = ListingRequestContext {
        organization_id: "other-org".to_string(),
        ..member_listing
    };
    assert!(repository
        .find_publisher_member_role(
            &foreign_member_listing,
            &publisher_id,
            "publisher-member",
        )
        .await
        .expect("foreign member role lookup")
        .is_none());

    seed_listing(
        &pool,
        TENANT,
        "org-listing-2",
        "org-listing-slug-2",
        "active",
    )
    .await;
    let owner_next = repository
        .find_listings_by_publisher(&owner, &publisher_id, Some("org-listing"), 20)
        .await
        .expect("owner cursor page");
    assert_eq!(owner_next.len(), 1);
    assert_eq!(owner_next[0].id.as_str(), "org-listing-2");
    assert!(repository
        .find_listings_by_publisher(&foreign, &publisher_id, Some("org-listing"), 20)
        .await
        .expect("foreign cursor page")
        .is_empty());

    let compliance_repository =
        SqlxComplianceRepository::new(AppstoreSqlxDb::sqlite(pool.clone()));
    let compliance_owner = ComplianceRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: Some("0".to_string()),
        user_id: Some("publisher-owner".to_string()),
        request_id: "compliance-scope".to_string(),
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    };
    let compliance_foreign = ComplianceRequestContext {
        organization_id: Some("other-org".to_string()),
        ..compliance_owner.clone()
    };
    assert_eq!(
        compliance_repository
            .find_publisher_member_role(&compliance_foreign, &publisher_id, "publisher-owner")
            .await
            .expect("compliance foreign owner membership")
            .as_deref(),
        None
    );
    assert_eq!(
        compliance_repository
            .find_publisher_member_role(&compliance_owner, &publisher_id, "publisher-owner")
            .await
            .expect("compliance owner membership")
            .as_deref(),
        Some("owner")
    );
    assert_eq!(
        compliance_repository
            .find_publisher_member_role(&compliance_foreign, &publisher_id, "publisher-member")
            .await
            .expect("compliance membership")
            .as_deref(),
        None
    );
    assert_eq!(
        compliance_repository
            .find_publisher_member_role(&compliance_owner, &publisher_id, "publisher-member")
            .await
            .expect("compliance owner membership")
            .as_deref(),
        Some("admin")
    );

    let moderation_repository =
        SqlxModerationRepository::new(AppstoreSqlxDb::sqlite(pool.clone()));
    let moderation_owner = ModerationRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: Some("0".to_string()),
        user_id: Some("publisher-owner".to_string()),
        request_id: "moderation-scope".to_string(),
        trace_id: None,
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    };
    let moderation_foreign = ModerationRequestContext {
        organization_id: Some("other-org".to_string()),
        ..moderation_owner.clone()
    };
    assert_eq!(
        moderation_repository
            .find_publisher_member_role(&moderation_foreign, &publisher_id, "publisher-owner")
            .await
            .expect("moderation foreign owner membership")
            .as_deref(),
        None
    );
    assert_eq!(
        moderation_repository
            .find_publisher_member_role(&moderation_owner, &publisher_id, "publisher-owner")
            .await
            .expect("moderation owner membership")
            .as_deref(),
        Some("owner")
    );
    assert_eq!(
        moderation_repository
            .find_publisher_member_role(&moderation_foreign, &publisher_id, "publisher-member")
            .await
            .expect("moderation membership")
            .as_deref(),
        None
    );
    assert_eq!(
        moderation_repository
            .find_publisher_member_role(&moderation_owner, &publisher_id, "publisher-member")
            .await
            .expect("moderation owner membership")
            .as_deref(),
        Some("admin")
    );

    let release_repository = SqlxReleaseRepository::new(AppstoreSqlxDb::sqlite(pool.clone()));
    let release_owner = ReleaseRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: Some("0".to_string()),
        user_id: Some("publisher-owner".to_string()),
        request_id: "release-scope".to_string(),
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    };
    let release_foreign = ReleaseRequestContext {
        organization_id: Some("other-org".to_string()),
        ..release_owner.clone()
    };
    assert_eq!(
        release_repository
            .find_publisher_member_role(&release_foreign, &publisher_id, "publisher-owner")
            .await
            .expect("release foreign owner membership")
            .as_deref(),
        None
    );
    assert_eq!(
        release_repository
            .find_publisher_member_role(&release_owner, &publisher_id, "publisher-owner")
            .await
            .expect("release owner membership")
            .as_deref(),
        Some("owner")
    );
    assert_eq!(
        release_repository
            .find_publisher_member_role(&release_foreign, &publisher_id, "publisher-member")
            .await
            .expect("release membership")
            .as_deref(),
        None
    );
    assert_eq!(
        release_repository
            .find_publisher_member_role(&release_owner, &publisher_id, "publisher-member")
            .await
            .expect("release owner membership")
            .as_deref(),
        Some("admin")
    );
    let compliance_service = ComplianceService::new(compliance_repository);
    let mut foreign_writer = compliance_foreign.clone();
    foreign_writer.permission_scopes = vec![
        "appstore.listings.write".to_string(),
        "appstore.listings.admin".to_string(),
    ];
    let denied = compliance_service
        .update_compliance_profile(
            &foreign_writer,
            UpdateComplianceProfileRequest::new("org-listing"),
        )
        .await
        .expect_err("foreign organization admin cannot update compliance");
    assert!(matches!(
        denied,
        sdkwork_appstore_compliance_service::error::AppstoreServiceError::NotFound(_)
    ));
    let mut owner_writer = compliance_owner.clone();
    owner_writer.permission_scopes = vec![
        "appstore.listings.write".to_string(),
        "appstore.listings.admin".to_string(),
    ];
    let _owned_update = compliance_service
        .update_compliance_profile(
            &owner_writer,
            UpdateComplianceProfileRequest::new("org-listing"),
        )
        .await
        .expect("owning organization admin can update compliance");
    sqlx::query(
        r#"INSERT INTO appstore_application_release (
            id, tenant_id, organization_id, listing_id, release_no, channel_id,
            version_name, version_code, release_status, created_at, updated_at
        ) VALUES ('release-org-scope', ?, '0', 'org-listing', 'REL-SCOPE', 'channel-1',
                  '1.0.0', '100', 'draft', '2025-01-01T00:00:00+00:00',
                  '2025-01-01T00:00:00+00:00')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed organization release");
    assert_eq!(
        release_repository
            .find_releases_filtered(&release_owner, &ReleaseListFilter::default(), None, 20)
            .await
            .expect("owning organization releases")
            .len(),
        1
    );
    assert!(release_repository
        .find_releases_filtered(&release_foreign, &ReleaseListFilter::default(), None, 20)
        .await
        .expect("foreign organization releases")
        .is_empty());
    assert!(release_repository
        .find_releases_filtered(
            &release_owner,
            &ReleaseListFilter::default(),
            Some("release-org-scope"),
            20,
        )
        .await
        .expect("owning organization release cursor")
        .is_empty());
    sqlx::query(
        r#"INSERT INTO appstore_download_grant (
            id, tenant_id, organization_id, grant_no, listing_id, release_id, artifact_id, user_id,
            grant_status, grant_reason, expires_at, created_at, updated_at
        ) VALUES ('grant-org-scope', ?, '0', 'GRANT-SCOPE', 'org-listing', 'release-org-scope',
                  'artifact-1', 'publisher-owner', 'active', 'admin', '2030-01-01T00:00:00+00:00',
                  '2025-01-01T00:00:00+00:00', '2025-01-01T00:00:00+00:00')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed organization grant");
    assert_eq!(
        release_repository
            .find_download_grants_filtered(&release_owner, &DownloadGrantFilter::default(), None, 20)
            .await
            .expect("owning organization grants")
            .len(),
        1
    );
    assert!(release_repository
        .find_download_grants_filtered(&release_foreign, &DownloadGrantFilter::default(), None, 20)
        .await
        .expect("foreign organization grants")
        .is_empty());
    let release_service = ReleaseService::new(release_repository);
    let mut foreign_release_writer = release_foreign.clone();
    foreign_release_writer.permission_scopes = vec![
        "appstore.listings.write".to_string(),
        "appstore.listings.admin".to_string(),
    ];
    let denied = release_service
        .update_release(
            &foreign_release_writer,
            UpdateReleaseRequest::new("release-org-scope"),
        )
        .await
        .expect_err("foreign organization admin cannot update release");
    assert!(matches!(
        denied,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    let mut owner_release_writer = release_owner.clone();
    owner_release_writer.permission_scopes = vec![
        "appstore.listings.write".to_string(),
        "appstore.listings.admin".to_string(),
    ];
    let _owned_release_update = release_service
        .update_release(
            &owner_release_writer,
            UpdateReleaseRequest::new("release-org-scope"),
        )
        .await
        .expect("owning organization admin can update release");
    let denied_retire = release_service
        .admin_retire_release(
            &foreign_release_writer,
            AdminRetireReleaseRequest::new("release-org-scope"),
        )
        .await
        .expect_err("foreign organization admin cannot retire release");
    assert!(matches!(
        denied_retire,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    let denied_rollout = release_service
        .admin_update_rollout(
            &foreign_release_writer,
            AdminUpdateRolloutRequest::new("release-org-scope", "full", 100),
        )
        .await
        .expect_err("foreign organization admin cannot update release rollout");
    assert!(matches!(
        denied_rollout,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    sqlx::query(
        r#"INSERT INTO appstore_application_release_artifact (
            id, tenant_id, organization_id, release_id, artifact_no, platform, architecture,
            package_format, artifact_status, drive_node_id, file_size_bytes, content_type,
            checksum_sha256, created_at, updated_at
        ) VALUES ('artifact-org-scope', ?, '0', 'release-org-scope', 'ART-SCOPE', 'windows',
                  'x86_64', 'msi', 'verified', 'drive-node-scope', '1048576',
                  'application/octet-stream', 'checksum-scope',
                  '2025-01-01T00:00:00+00:00', '2025-01-01T00:00:00+00:00')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed verified organization release artifact");
    let denied_grant = release_service
        .create_admin_download_grant(
            &foreign_release_writer,
            CreateAdminDownloadGrantRequest::new("artifact-org-scope"),
        )
        .await
        .expect_err("foreign organization admin cannot create an administrator download grant");
    assert!(matches!(
        denied_grant,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    sqlx::query(
        r#"INSERT INTO appstore_application_release_artifact (
            id, tenant_id, organization_id, release_id, artifact_no, platform, architecture,
            package_format, artifact_status, drive_node_id, file_size_bytes, content_type,
            checksum_sha256, created_at, updated_at
        ) VALUES ('artifact-org-unverified', ?, '0', 'release-org-scope', 'ART-UNVERIFIED',
                  'windows', 'aarch64', 'msi', 'pending', 'drive-node-unverified', '1048576',
                  'application/octet-stream', 'checksum-unverified',
                  '2025-01-01T00:00:00+00:00', '2025-01-01T00:00:00+00:00')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed unverified organization release artifact");
    let denied_unverified = release_service
        .create_admin_download_grant(
            &foreign_release_writer,
            CreateAdminDownloadGrantRequest::new("artifact-org-unverified"),
        )
        .await
        .expect_err("foreign organization must not learn the artifact state");
    assert!(matches!(
        denied_unverified,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    let denied_revoke = release_service
        .revoke_download_grant(
            &foreign_release_writer,
            RevokeDownloadGrantRequest::new("grant-org-scope"),
        )
        .await
        .expect_err("foreign organization admin cannot revoke download grant");
    assert!(matches!(
        denied_revoke,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    let denied_consume = release_service
        .consume_download_grant(
            &foreign_release_writer,
            ConsumeDownloadGrantRequest::new("grant-org-scope"),
        )
        .await
        .expect_err("foreign organization cannot consume another organization's grant");
    assert!(matches!(
        denied_consume,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    let _revoked = release_service
        .revoke_download_grant(
            &owner_release_writer,
            RevokeDownloadGrantRequest::new("grant-org-scope").with_reason(
                Some("admin".to_string()),
                Some("organization regression".to_string()),
            ),
        )
        .await
        .expect("owning organization admin can revoke download grant");
    sqlx::query(
        r#"INSERT INTO appstore_download_grant (
            id, tenant_id, organization_id, grant_no, listing_id, release_id, artifact_id, user_id,
            grant_status, grant_reason, expires_at, created_at, updated_at
        ) VALUES ('grant-org-consume', ?, '0', 'GRANT-CONSUME', 'org-listing', 'release-org-scope',
                  'artifact-1', 'publisher-owner', 'active', 'admin',
                  '2030-01-01T00:00:00+00:00', '2025-01-01T00:00:00+00:00',
                  '2025-01-01T00:00:00+00:00')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed consumable organization grant");
    let consumed = release_service
        .consume_download_grant(
            &owner_release_writer,
            ConsumeDownloadGrantRequest::new("grant-org-consume"),
        )
        .await
        .expect("owning organization member consumes grant");
    assert_eq!(consumed.grant.grant_status, sdkwork_appstore_release_service::domain::models::GrantStatus::Consumed);
    let mut foreign_reader = release_foreign.clone();
    foreign_reader.permission_scopes = vec!["appstore.listings.admin.read".to_string()];
    let hidden = release_service
        .retrieve_release_for_admin(
            &foreign_reader,
            RetrieveReleaseRequest::new("release-org-scope"),
        )
        .await
        .expect("foreign admin detail query");
    assert!(hidden.release.is_none());
    let mut owner_reader = release_owner.clone();
    owner_reader.permission_scopes = vec!["appstore.listings.admin.read".to_string()];
    let visible = release_service
        .retrieve_release_for_admin(
            &owner_reader,
            RetrieveReleaseRequest::new("release-org-scope"),
        )
        .await
        .expect("owner admin detail query");
    assert!(visible.release.is_some());
    let denied_artifacts = release_service
        .list_release_artifacts(
            &foreign_reader,
            ListReleaseArtifactsRequest::new("release-org-scope"),
        )
        .await
        .expect_err("foreign organization admin cannot list release artifacts");
    assert!(matches!(
        denied_artifacts,
        sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(_)
    ));
    let visible_artifacts = release_service
        .list_release_artifacts(
            &owner_reader,
            ListReleaseArtifactsRequest::new("release-org-scope"),
        )
        .await
        .expect("owner admin artifact list");
    assert_eq!(visible_artifacts.artifacts.len(), 2);
}
