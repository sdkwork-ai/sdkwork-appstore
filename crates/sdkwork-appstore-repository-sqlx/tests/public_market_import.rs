//! Public-market list/import integration tests over the real SQLx repositories
//! and the SQLite baseline fixture.

use chrono::Utc;
use sqlx::SqlitePool;

use sdkwork_appstore_catalog_service::context::AppstoreRequestContext as CatalogContext;
use sdkwork_appstore_catalog_service::domain::commands::{
    CategoriesListRequest, CollectionsListRequest, FeaturedListRequest,
    PublicCategoryImportRequest, PublicCollectionImportRequest, PublicFeaturedSlotImportRequest,
};
use sdkwork_appstore_catalog_service::{
    AppstoreServiceError as CatalogError, CatalogOperations, CatalogService,
};
use sdkwork_appstore_listing_service::context::AppstoreRequestContext as ListingContext;
use sdkwork_appstore_listing_service::domain::commands::{
    AdminListListingsRequest, AdminRetrieveListingRequest,
};
use sdkwork_appstore_listing_service::{
    AppstoreServiceError as ListingError, ListingOperations, ListingService,
};
use sdkwork_appstore_repository_sqlx::pool::AppstoreSqlxDb;
use sdkwork_appstore_repository_sqlx::repository::catalog_repository::SqlxCatalogRepository;
use sdkwork_appstore_repository_sqlx::repository::listing_repository::SqlxListingRepository;

const BASELINE_SQL: &str = include_str!(
    "../../../tests/fixtures/database/sqlite/ddl/baseline/sqlite/0001_appstore_baseline.sql"
);
const TENANT: &str = "100001";
const ORG: &str = "org-42";

async fn setup_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    for stmt in BASELINE_SQL.split(';') {
        let stmt = stmt.trim();
        if !stmt.is_empty() {
            sqlx::query(stmt).execute(&pool).await.unwrap();
        }
    }
    seed_public_market(&pool).await;
    pool
}

fn listing_ctx(org: &str) -> ListingContext {
    ListingContext {
        tenant_id: TENANT.to_string(),
        organization_id: org.to_string(),
        user_id: "operator-1".to_string(),
        request_id: "req-1".to_string(),
        trace_id: None,
        permission_scopes: vec!["appstore.listings.admin".to_string()],
        role_codes: Vec::new(),
    }
}

fn catalog_ctx(org: Option<&str>) -> CatalogContext {
    CatalogContext {
        tenant_id: TENANT.to_string(),
        organization_id: org.map(str::to_string),
        user_id: Some("operator-1".to_string()),
        request_id: "req-1".to_string(),
        permission_scopes: vec!["appstore.catalog.admin".to_string()],
        role_codes: Vec::new(),
    }
}

fn catalog_service(pool: &SqlitePool) -> CatalogService<SqlxCatalogRepository> {
    CatalogService::new(SqlxCatalogRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )))
}

fn listing_service(pool: &SqlitePool) -> ListingService<SqlxListingRepository> {
    ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )))
}

async fn seed_public_market(pool: &SqlitePool) {
    let now = Utc::now().to_rfc3339();
    // Public categories: root -> child.
    for (id, code, parent, level, sort) in [
        ("pub-cat-root", "public-root", None, 1, 10),
        ("pub-cat-child", "public-child", Some("pub-cat-root"), 2, 20),
    ] {
        sqlx::query(
            "INSERT INTO appstore_category \
             (id, tenant_id, organization_id, category_code, parent_category_id, category_level, category_status, sort_order, icon_media_resource_id, created_at, updated_at) \
             VALUES (?, ?, '0', ?, ?, ?, 'active', ?, NULL, ?, ?)",
        )
        .bind(id)
        .bind(TENANT)
        .bind(code)
        .bind(parent)
        .bind(level)
        .bind(sort)
        .bind(&now)
        .bind(&now)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO appstore_category_localization \
         (id, tenant_id, organization_id, category_id, locale, display_name, description, created_at, updated_at) \
         VALUES ('pub-loc-child', ?, '0', 'pub-cat-child', 'en-US', 'Public Child', NULL, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();

    // Public application + listing.
    sqlx::query(
        "INSERT INTO appstore_application \
         (id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug, display_name, default_locale, app_type, runtime_family, runtime_framework, app_status, distribution_status, review_status, monetization_mode, created_at, updated_at) \
         VALUES ('pub-app-1', ?, '0', 'pub-1', 'APP-PUB-1', 'pub-notes', 'pub-notes', 'Public Notes', 'en-US', 'app', 'PC', 'React', 'active', 'active', 'approved', 'FREE', ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_application_listing \
         (id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key, listing_slug, listing_type, pricing_model, listing_status, storefront_visibility, review_status, primary_category_id, default_locale, content_rating_json, featured_score, download_count, rating_count, version, created_at, updated_at) \
         VALUES ('pub-listing-1', ?, '0', 'pub-1', 'LST-PUB-1', 'pub-app-1', 'pub-notes', 'pub-notes', 'app', 'free', 'active', 'visible', 'approved', 'pub-cat-child', 'en-US', '{}', 5, 10, 1, 1, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_application_listing_localization \
         (id, tenant_id, organization_id, listing_id, locale, display_name, short_description, full_description, keywords_json, created_at, updated_at) \
         VALUES ('pub-listing-loc', ?, '0', 'pub-listing-1', 'en-US', 'Public Notes', 'short', 'full', '[]', ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_application_listing_media \
         (id, tenant_id, organization_id, listing_id, media_role, media_resource_id, platform_scope, sort_order, created_at, updated_at) \
         VALUES ('pub-media-1', ?, '0', 'pub-listing-1', 'ICON', 'media-pub', 'ALL', 0, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_application_listing_category_binding \
         (id, tenant_id, listing_id, category_id, is_primary, created_at) \
         VALUES ('pub-binding-1', ?, 'pub-listing-1', 'pub-cat-child', 1, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_application_release \
         (id, tenant_id, organization_id, listing_id, release_no, channel_id, version_name, version_code, build_number, release_status, manifest_snapshot_json, submitted_at, approved_at, published_at, version, created_at, updated_at) \
         VALUES ('pub-release-1', ?, '0', 'pub-listing-1', 'REL-PUB-1', 'stable', '1.0.0', '100', '1', 'published', '{}', ?, ?, ?, 1, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_application_release_artifact \
         (id, tenant_id, organization_id, release_id, artifact_no, platform, architecture, package_format, artifact_status, drive_node_id, file_size_bytes, content_type, checksum_sha256, signature_snapshot_json, created_at, updated_at) \
         VALUES ('pub-artifact-1', ?, '0', 'pub-release-1', 'ART-PUB-1', 'web', 'any', 'zip', 'verified', 'drive-1', '1024', 'application/zip', 'abc', '{}', ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE appstore_application_listing SET current_release_id = 'pub-release-1' \
         WHERE tenant_id = ? AND id = 'pub-listing-1'",
    )
    .bind(TENANT)
    .execute(pool)
    .await
    .unwrap();

    // Public collection with the public listing member.
    sqlx::query(
        "INSERT INTO appstore_catalog_collection \
         (id, tenant_id, organization_id, collection_code, collection_type, collection_status, audience_scope, sort_order, created_at, updated_at) \
         VALUES ('pub-col-1', ?, '0', 'public-picks', 'editorial', 'published', 'public', 10, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_catalog_collection_localization \
         (id, tenant_id, organization_id, collection_id, locale, display_name, description, created_at, updated_at) \
         VALUES ('pub-col-loc', ?, '0', 'pub-col-1', 'en-US', 'Public Picks', NULL, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO appstore_catalog_collection_item \
         (id, tenant_id, organization_id, collection_id, listing_id, sort_order, highlight_json, created_at) \
         VALUES ('pub-col-item', ?, '0', 'pub-col-1', 'pub-listing-1', 0, '{}', ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();

    // Public featured slot promoting the public listing.
    sqlx::query(
        "INSERT INTO appstore_catalog_featured_slot \
         (id, tenant_id, organization_id, slot_code, listing_id, slot_status, audience_scope, platform_scope, region_scope_json, starts_at, ends_at, created_at, updated_at) \
         VALUES ('pub-slot-1', ?, '0', 'public-hero', 'pub-listing-1', 'active', 'public', 'ALL', '[]', ?, ?, ?, ?)",
    )
    .bind(TENANT)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn count(pool: &SqlitePool, sql: &'static str, org: &str) -> i64 {
    let (total,): (i64,) = sqlx::query_as(sql)
        .bind(TENANT)
        .bind(org)
        .fetch_one(pool)
        .await
        .unwrap();
    total
}

#[tokio::test]
async fn public_listings_list_and_import_clone_owned_records() {
    let pool = setup_db().await;
    let service = listing_service(&pool);
    let org_ctx = listing_ctx(ORG);

    let public_page = service
        .admin_public_list_listings(&org_ctx, AdminListListingsRequest::new())
        .await
        .unwrap();
    assert_eq!(public_page.listings.len(), 1);
    assert_eq!(public_page.listings[0].listing.id.as_str(), "pub-listing-1");

    let imported = service
        .admin_import_public_listing(&org_ctx, AdminRetrieveListingRequest::new("pub-listing-1"))
        .await
        .unwrap();
    let record = imported.listing.expect("imported record");
    assert_ne!(record.listing.id.as_str(), "pub-listing-1");
    assert_eq!(record.listing.organization_id, ORG);
    assert_eq!(record.listing.listing_slug, "pub-notes");
    assert!(record.listing.current_release_id.is_some());

    // Required child rows were cloned into the organization scope.
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_listing WHERE tenant_id = ? AND organization_id = ? AND listing_slug = 'pub-notes'",
            ORG,
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_listing_localization WHERE tenant_id = ? AND organization_id = ?",
            ORG,
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_listing_media WHERE tenant_id = ? AND organization_id = ?",
            ORG,
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_release WHERE tenant_id = ? AND organization_id = ?",
            ORG,
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_release_artifact WHERE tenant_id = ? AND organization_id = ? AND artifact_no = 'ART-PUB-1'",
            ORG,
        )
        .await,
        1
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_category WHERE tenant_id = ? AND organization_id = ? AND category_code = 'public-child'",
            ORG,
        )
        .await,
        1
    );

    // Public originals stay in the tenant-global bucket.
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_listing WHERE tenant_id = ? AND organization_id = '0' AND id = 'pub-listing-1'",
            ORG,
        )
        .await,
        1
    );

    // A second import conflicts; a TENANT login is rejected with 40304.
    let conflict = service
        .admin_import_public_listing(&org_ctx, AdminRetrieveListingRequest::new("pub-listing-1"))
        .await
        .unwrap_err();
    assert!(matches!(conflict, ListingError::Conflict(_)));

    let tenant_err = service
        .admin_import_public_listing(
            &listing_ctx("0"),
            AdminRetrieveListingRequest::new("pub-listing-1"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        tenant_err,
        ListingError::OrganizationScopeRequired(_)
    ));
}

#[tokio::test]
async fn public_categories_collections_and_featured_slots_import_with_org_scope() {
    let pool = setup_db().await;
    let service = catalog_service(&pool);
    let org_ctx = catalog_ctx(Some(ORG));

    // Public lists read the tenant-global tier under an organization login.
    let categories = service
        .admin_public_categories_list(&org_ctx, CategoriesListRequest::new())
        .await
        .unwrap();
    assert_eq!(categories.categories.len(), 2);

    let imported_category = service
        .import_public_category(&org_ctx, PublicCategoryImportRequest::new("public-child"))
        .await
        .unwrap();
    assert_eq!(imported_category.category.category_code, "public-child");
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_category WHERE tenant_id = ? AND organization_id = ?",
            ORG,
        )
        .await,
        2
    );
    let category_conflict = service
        .import_public_category(&org_ctx, PublicCategoryImportRequest::new("public-child"))
        .await
        .unwrap_err();
    assert!(matches!(category_conflict, CatalogError::AlreadyExists(_)));

    let collections = service
        .admin_public_collections_list(&org_ctx, CollectionsListRequest::new())
        .await
        .unwrap();
    assert_eq!(collections.collections.len(), 1);
    let imported_collection = service
        .import_public_collection(&org_ctx, PublicCollectionImportRequest::new("public-picks"))
        .await
        .unwrap();
    assert_eq!(
        imported_collection.collection.collection_code,
        "public-picks"
    );
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_listing WHERE tenant_id = ? AND organization_id = ? AND listing_slug = 'pub-notes'",
            ORG,
        )
        .await,
        1
    );
    let collection_conflict = service
        .import_public_collection(&org_ctx, PublicCollectionImportRequest::new("public-picks"))
        .await
        .unwrap_err();
    assert!(matches!(
        collection_conflict,
        CatalogError::AlreadyExists(_)
    ));

    let slots = service
        .admin_public_featured_list(&org_ctx, FeaturedListRequest::new())
        .await
        .unwrap();
    assert_eq!(slots.slots.len(), 1);
    let imported_slot = service
        .import_public_featured_slot(
            &org_ctx,
            PublicFeaturedSlotImportRequest::new("public-hero"),
        )
        .await
        .unwrap();
    assert_eq!(imported_slot.slot.slot_code, "public-hero");
    assert_ne!(imported_slot.slot.listing_id, "pub-listing-1");
    assert_eq!(
        count(
            &pool,
            "SELECT COUNT(*) FROM appstore_application_listing WHERE tenant_id = ? AND organization_id = ? AND listing_slug = 'pub-notes'",
            ORG,
        )
        .await,
        1,
        "the featured slot reuses the already-imported organization listing"
    );
    let slot_conflict = service
        .import_public_featured_slot(
            &org_ctx,
            PublicFeaturedSlotImportRequest::new("public-hero"),
        )
        .await
        .unwrap_err();
    assert!(matches!(slot_conflict, CatalogError::AlreadyExists(_)));

    // TENANT (scope 0) imports are rejected with organization-scope-required.
    let tenant_ctx = catalog_ctx(Some("0"));
    assert!(matches!(
        service
            .import_public_category(
                &tenant_ctx,
                PublicCategoryImportRequest::new("public-child")
            )
            .await
            .unwrap_err(),
        CatalogError::OrganizationScopeRequired(_)
    ));
    assert!(matches!(
        service
            .import_public_collection(
                &tenant_ctx,
                PublicCollectionImportRequest::new("public-picks")
            )
            .await
            .unwrap_err(),
        CatalogError::OrganizationScopeRequired(_)
    ));
    assert!(matches!(
        service
            .import_public_featured_slot(
                &tenant_ctx,
                PublicFeaturedSlotImportRequest::new("public-hero")
            )
            .await
            .unwrap_err(),
        CatalogError::OrganizationScopeRequired(_)
    ));
}
