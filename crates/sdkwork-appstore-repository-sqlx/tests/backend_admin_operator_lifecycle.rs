//! Backend-admin operator lifecycle tests over the real sqlx repositories.
//!
//! Commercial store operations need a durable, reviewable trail. These tests
//! pin the three properties that make that trail trustworthy:
//!
//! - a takedown (suspend/delist), a release retirement, and a download-grant
//!   revocation each require a reason, because an unexplained removal is not
//!   auditable;
//! - the state change and its `appstore_operator_action` row commit together, so
//!   an auditor never sees one without the other;
//! - repeating the same console action is an idempotent success that does not
//!   append a second ledger row.

use chrono::Utc;
use sqlx::SqlitePool;

use sdkwork_appstore_authorization::operator_action::action_code;
use sdkwork_appstore_listing_service::{
    AdminListListingsRequest, AdminUpdateListingStatusRequest, AppstoreRequestContext,
    ListingOperations, ListingService,
};
use sdkwork_appstore_release_service::{
    AdminRetireReleaseRequest, AppstoreRequestContext as ReleaseContext, GrantStatus,
    ListDownloadGrantsRequest, ReleaseOperations, ReleaseService, RevokeDownloadGrantRequest,
};
use sdkwork_appstore_repository_sqlx::pool::AppstoreSqlxDb;
use sdkwork_appstore_repository_sqlx::repository::listing_repository::SqlxListingRepository;
use sdkwork_appstore_repository_sqlx::repository::release_repository::SqlxReleaseRepository;

const BASELINE_SQL: &str = include_str!(
    "../../../tests/fixtures/database/sqlite/ddl/baseline/sqlite/0001_appstore_baseline.sql"
);

const TENANT: &str = "100001";
const ADMIN_READ_SCOPE: &str = "appstore.listings.admin.read";
const ADMIN_ACTION_SCOPE: &str = "appstore.listings.admin";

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

fn operator_ctx() -> AppstoreRequestContext {
    AppstoreRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: "org-1".to_string(),
        user_id: "operator-user".to_string(),
        request_id: "req-operator".to_string(),
        trace_id: Some("trace-operator".to_string()),
        permission_scopes: vec![ADMIN_READ_SCOPE.to_string(), ADMIN_ACTION_SCOPE.to_string()],
        role_codes: Vec::new(),
    }
}

fn release_ctx() -> ReleaseContext {
    ReleaseContext {
        tenant_id: TENANT.to_string(),
        organization_id: Some("org-1".to_string()),
        user_id: Some("operator-user".to_string()),
        request_id: "req-operator".to_string(),
        permission_scopes: vec![ADMIN_READ_SCOPE.to_string(), ADMIN_ACTION_SCOPE.to_string()],
        role_codes: Vec::new(),
    }
}

async fn insert_listing(pool: &SqlitePool, listing_id: &str, listing_status: &str) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_application_listing (
            id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key,
            listing_slug, listing_type, pricing_model, listing_status, storefront_visibility,
            review_status, default_locale, content_rating_json, featured_score, download_count,
            rating_count, version, published_at, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(listing_id)
    .bind(TENANT)
    .bind("org-1")
    .bind("publisher-1")
    .bind(format!("LN-{listing_id}"))
    .bind(format!("app-{listing_id}"))
    .bind(format!("app.{listing_id}"))
    .bind(format!("slug-{listing_id}"))
    .bind("APP")
    .bind("FREE")
    .bind(listing_status)
    .bind("visible")
    .bind("approved")
    .bind("zh-CN")
    .bind("{}")
    .bind(0)
    .bind(0)
    .bind(0)
    .bind(1)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_published_release(pool: &SqlitePool, release_id: &str, listing_id: &str) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_application_release (
            id, tenant_id, organization_id, listing_id, release_no, channel_id,
            version_name, version_code, release_status, manifest_snapshot_json,
            version, published_at, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(release_id)
    .bind(TENANT)
    .bind("org-1")
    .bind(listing_id)
    .bind(format!("RL-{release_id}"))
    .bind("stable")
    .bind("1.0.0")
    .bind("100")
    .bind("published")
    .bind("{}")
    .bind(1)
    .bind(&now)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_grant(pool: &SqlitePool, grant_id: &str, listing_id: &str, status: &str) {
    let now = Utc::now();
    sqlx::query(
        r#"INSERT INTO appstore_download_grant (
            id, tenant_id, organization_id, grant_no, listing_id, release_id, artifact_id,
            user_id, grant_status, grant_reason, expires_at, download_count,
            max_download_count, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(grant_id)
    .bind(TENANT)
    .bind("org-1")
    .bind(format!("DG-{grant_id}"))
    .bind(listing_id)
    .bind("release-1")
    .bind("artifact-1")
    .bind("buyer-1")
    .bind(status)
    .bind("purchase")
    .bind((now + chrono::Duration::minutes(10)).to_rfc3339())
    .bind(0)
    .bind(1)
    .bind(now.to_rfc3339())
    .bind(now.to_rfc3339())
    .execute(pool)
    .await
    .unwrap();
}

async fn ledger_rows(pool: &SqlitePool, target_id: &str) -> Vec<(String, String, Option<String>)> {
    sqlx::query_as::<_, (String, String, Option<String>)>(
        r#"SELECT action_code, actor_id, reason_detail FROM appstore_operator_action
           WHERE tenant_id = ? AND target_id = ? ORDER BY created_at ASC"#,
    )
    .bind(TENANT)
    .bind(target_id)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn suspending_a_listing_requires_a_reason_and_records_the_operator() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    let without_reason = service
        .admin_update_status(
            &ctx,
            AdminUpdateListingStatusRequest::new("listing-1", "suspended"),
        )
        .await;
    assert!(
        without_reason.is_err(),
        "a takedown without a reason must be rejected"
    );

    let result = service
        .admin_update_status(
            &ctx,
            AdminUpdateListingStatusRequest::new("listing-1", "suspended").with_reason(
                Some("policy_violation".to_string()),
                Some("leaked content".to_string()),
            ),
        )
        .await
        .unwrap();

    assert_eq!(result.listing.listing_status.as_str(), "suspended");
    assert_eq!(
        result.listing.storefront_visibility.as_str(),
        "hidden",
        "a suspended listing must leave the storefront"
    );
    assert!(
        result.listing.delisted_at.is_some(),
        "the delist marker records when the listing left sale"
    );

    let rows = ledger_rows(&pool, "listing-1").await;
    assert_eq!(rows.len(), 1, "exactly one ledger row per transition");
    assert_eq!(rows[0].0, action_code::LISTING_STATUS_UPDATE);
    assert_eq!(rows[0].1, "operator-user");
    assert_eq!(rows[0].2.as_deref(), Some("leaked content"));
}

#[tokio::test]
async fn repeating_a_listing_takedown_is_idempotent() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();
    let request = || {
        AdminUpdateListingStatusRequest::new("listing-1", "delisted")
            .with_reason(None, Some("duplicate listing".to_string()))
    };

    service.admin_update_status(&ctx, request()).await.unwrap();
    service.admin_update_status(&ctx, request()).await.unwrap();

    let rows = ledger_rows(&pool, "listing-1").await;
    assert_eq!(
        rows.len(),
        1,
        "a retried console action must not append a second row"
    );
}

#[tokio::test]
async fn reinstating_a_listing_clears_the_delist_marker_and_returns_it_to_sale() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    service
        .admin_update_status(
            &ctx,
            AdminUpdateListingStatusRequest::new("listing-1", "delisted")
                .with_reason(Some("policy_violation".to_string()), None),
        )
        .await
        .unwrap();
    let reinstated = service
        .admin_update_status(
            &ctx,
            AdminUpdateListingStatusRequest::new("listing-1", "active"),
        )
        .await
        .unwrap();

    assert_eq!(reinstated.listing.listing_status.as_str(), "active");
    assert_eq!(reinstated.listing.storefront_visibility.as_str(), "visible");
    assert_eq!(reinstated.listing.delisted_at, None);
    assert_eq!(
        ledger_rows(&pool, "listing-1").await.len(),
        2,
        "both transitions are auditable"
    );
}

#[tokio::test]
async fn operators_cannot_publish_a_draft_listing_without_moderation() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "draft").await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    let result = service
        .admin_update_status(
            &ctx,
            AdminUpdateListingStatusRequest::new("listing-1", "active"),
        )
        .await;
    assert!(
        result.is_err(),
        "publication stays with moderation approval, not an operator toggle"
    );
    assert!(ledger_rows(&pool, "listing-1").await.is_empty());
}

#[tokio::test]
async fn retiring_a_release_requires_a_reason_and_records_the_operator() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    insert_published_release(&pool, "release-1", "listing-1").await;
    let service = ReleaseService::new(SqlxReleaseRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = release_ctx();

    let without_reason = service
        .admin_retire_release(&ctx, AdminRetireReleaseRequest::new("release-1"))
        .await;
    assert!(without_reason.is_err(), "a takedown needs a reason");

    let retired = service
        .admin_retire_release(
            &ctx,
            AdminRetireReleaseRequest::new("release-1").with_reason(
                Some("security".to_string()),
                Some("compromised build".to_string()),
            ),
        )
        .await
        .unwrap();
    assert_eq!(retired.release.release_status.as_str(), "retired");
    assert!(retired.release.retired_at.is_some());

    // Retrying is a success that does not append a second row.
    service
        .admin_retire_release(
            &ctx,
            AdminRetireReleaseRequest::new("release-1")
                .with_reason(Some("security".to_string()), None),
        )
        .await
        .unwrap();

    let rows = ledger_rows(&pool, "release-1").await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, action_code::RELEASE_RETIRE);
}

#[tokio::test]
async fn revoking_a_grant_stops_it_from_being_consumable() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    insert_grant(&pool, "grant-1", "listing-1", "active").await;
    let service = ReleaseService::new(SqlxReleaseRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = release_ctx();

    let without_reason = service
        .revoke_download_grant(&ctx, RevokeDownloadGrantRequest::new("grant-1"))
        .await;
    assert!(without_reason.is_err(), "a revocation needs a reason");

    let revoked = service
        .revoke_download_grant(
            &ctx,
            RevokeDownloadGrantRequest::new("grant-1").with_reason(
                Some("leak".to_string()),
                Some("URL posted publicly".to_string()),
            ),
        )
        .await
        .unwrap();
    assert_eq!(revoked.grant.grant_status, GrantStatus::Revoked);

    let listed = service
        .list_download_grants(&ctx, ListDownloadGrantsRequest::new())
        .await
        .unwrap();
    assert_eq!(listed.grants.len(), 1);
    assert_eq!(listed.grants[0].grant_status, GrantStatus::Revoked);

    let rows = ledger_rows(&pool, "grant-1").await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, action_code::DOWNLOAD_GRANT_REVOKE);
}

#[tokio::test]
async fn the_grant_inventory_filters_and_pages_by_cursor() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    insert_grant(&pool, "grant-1", "listing-1", "active").await;
    insert_grant(&pool, "grant-2", "listing-1", "consumed").await;
    insert_grant(&pool, "grant-3", "listing-1", "revoked").await;
    let service = ReleaseService::new(SqlxReleaseRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = release_ctx();

    let active_only = service
        .list_download_grants(
            &ctx,
            ListDownloadGrantsRequest::new().with_grant_status("active"),
        )
        .await
        .unwrap();
    assert_eq!(active_only.grants.len(), 1);
    assert_eq!(active_only.grants[0].id.as_str(), "grant-1");

    let first_page = service
        .list_download_grants(&ctx, ListDownloadGrantsRequest::new().with_page_size(2))
        .await
        .unwrap();
    assert_eq!(first_page.grants.len(), 2);
    assert!(first_page.has_more);

    let second_page = service
        .list_download_grants(
            &ctx,
            ListDownloadGrantsRequest::new()
                .with_page_size(2)
                .with_cursor(first_page.next_cursor.clone().unwrap_or_default()),
        )
        .await
        .unwrap();
    assert_eq!(second_page.grants.len(), 1);
    assert!(!second_page.has_more);
}

#[tokio::test]
async fn the_listing_inventory_searches_on_the_server_and_escapes_wildcards() {
    let pool = setup_db().await;
    insert_listing(&pool, "alpha", "active").await;
    insert_listing(&pool, "beta", "active").await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    // The seed helper derives `slug-<id>`, `LN-<id>`, and `app.<id>` from the id.
    let matched = service
        .admin_list_listings(&ctx, AdminListListingsRequest::new().with_q("alp"))
        .await
        .unwrap();
    assert_eq!(matched.listings.len(), 1);
    assert_eq!(matched.listings[0].listing.id.as_str(), "alpha");

    // A wildcard in the operator's input is data, not a pattern: `%` must not
    // widen the match.
    let wildcard = service
        .admin_list_listings(&ctx, AdminListListingsRequest::new().with_q("alp%"))
        .await
        .unwrap();
    assert!(
        wildcard.listings.is_empty(),
        "a literal percent sign must not match every row"
    );
}

#[tokio::test]
async fn the_operator_inventory_projects_name_icon_and_categories() {
    let pool = setup_db().await;
    insert_listing(&pool, "alpha", "active").await;
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"INSERT INTO appstore_application_listing_localization (
            id, tenant_id, organization_id, listing_id, locale, display_name,
            short_description, full_description, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind("loc-alpha")
    .bind(TENANT)
    .bind("org-1")
    .bind("alpha")
    .bind("zh-CN")
    .bind("Alpha 应用")
    .bind("short")
    .bind("full")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT INTO appstore_application_listing_media (
            id, tenant_id, organization_id, listing_id, media_role, media_resource_id,
            created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind("media-alpha")
    .bind(TENANT)
    .bind("org-1")
    .bind("alpha")
    .bind("icon")
    .bind("asset-icon-alpha")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    for (id, code, sort_order, name) in [
        ("category-tools", "tools", 0, "工具"),
        ("category-games", "games", 1, "游戏"),
    ] {
        sqlx::query(
            r#"INSERT INTO appstore_category (
                id, tenant_id, category_code, category_level, category_status,
                sort_order, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(id)
        .bind(TENANT)
        .bind(code)
        .bind(1)
        .bind("active")
        .bind(sort_order)
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query(
            r#"INSERT INTO appstore_category_localization (
                id, tenant_id, category_id, locale, display_name, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(format!("{id}-loc"))
        .bind(TENANT)
        .bind(id)
        .bind("zh-CN")
        .bind(name)
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .unwrap();
    }

    sqlx::query(
        r#"INSERT INTO appstore_application_listing_category_binding (
            id, tenant_id, listing_id, category_id, is_primary, created_at
        ) VALUES (?, ?, ?, ?, ?, ?)"#,
    )
    .bind("binding-tools")
    .bind(TENANT)
    .bind("alpha")
    .bind("category-tools")
    .bind(1)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        r#"INSERT INTO appstore_application_listing_category_binding (
            id, tenant_id, listing_id, category_id, is_primary, created_at
        ) VALUES (?, ?, ?, ?, ?, ?)"#,
    )
    .bind("binding-games")
    .bind(TENANT)
    .bind("alpha")
    .bind("category-games")
    .bind(0)
    .bind(&now)
    .execute(&pool)
    .await
    .unwrap();

    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let page = service
        .admin_list_listings(&operator_ctx(), AdminListListingsRequest::new())
        .await
        .unwrap();

    let row = &page.listings[0];
    assert_eq!(row.display_name, "Alpha 应用");
    assert_eq!(
        row.icon_media_resource_id.as_deref(),
        Some("asset-icon-alpha")
    );
    assert_eq!(row.categories.len(), 2);
    assert_eq!(row.categories[0].display_name, "工具");
    assert!(row.categories[0].is_primary);
    assert_eq!(row.categories[1].display_name, "游戏");
    assert!(!row.categories[1].is_primary);
}

#[tokio::test]
async fn foreign_organization_cannot_read_or_suspend_a_listing() {
    let pool = setup_db().await;
    insert_listing(&pool, "listing-1", "active").await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let mut foreign = operator_ctx();
    foreign.organization_id = "org-2".to_string();

    let page = service
        .admin_list_listings(&foreign, AdminListListingsRequest::new())
        .await
        .unwrap();
    assert!(page.listings.is_empty());

    let detail = service
        .admin_retrieve_listing(
            &foreign,
            sdkwork_appstore_listing_service::AdminRetrieveListingRequest::new("listing-1"),
        )
        .await
        .unwrap();
    assert!(detail.listing.is_none());

    let update = service
        .admin_update_status(
            &foreign,
            AdminUpdateListingStatusRequest::new("listing-1", "suspended").with_reason(
                Some("policy_violation".to_string()),
                Some("foreign organization".to_string()),
            ),
        )
        .await;
    assert!(update.is_err(), "a foreign organization must not suspend the listing");

    let own = service
        .admin_update_status(
            &operator_ctx(),
            AdminUpdateListingStatusRequest::new("listing-1", "suspended").with_reason(
                Some("policy_violation".to_string()),
                Some("own organization".to_string()),
            ),
        )
        .await
        .unwrap();
    assert_eq!(own.listing.listing_status.as_str(), "suspended");
}
