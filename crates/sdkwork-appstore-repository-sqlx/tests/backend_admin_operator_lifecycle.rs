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
    AdminListListingsRequest, AdminRetrieveListingsSummaryRequest, AdminUpdateListingStatusRequest,
    AppstoreRequestContext, AppstoreServiceError, ListingOperations, ListingService,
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
                id, tenant_id, organization_id, category_code, category_level, category_status,
                sort_order, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(id)
        .bind(TENANT)
        .bind("org-1")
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
                id, tenant_id, organization_id, category_id, locale, display_name, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(format!("{id}-loc"))
        .bind(TENANT)
        .bind("org-1")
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
async fn the_listing_inventory_defaults_to_newest_first_and_pages_by_keyset() {
    let pool = setup_db().await;
    // Ids are intentionally not in creation order: the newest row must lead,
    // and rows created at the same timestamp fall back to id descending.
    for (id, created_at) in [
        ("listing-a", "2026-01-02T00:00:00.000000000+00:00"),
        ("listing-d", "2026-01-02T00:00:00.000000000+00:00"),
        ("listing-c", "2026-01-03T00:00:00.000000000+00:00"),
        ("listing-b", "2025-12-31T00:00:00.000000000+00:00"),
    ] {
        insert_listing(&pool, id, "active").await;
        sqlx::query("UPDATE appstore_application_listing SET created_at = ? WHERE id = ?")
            .bind(created_at)
            .bind(id)
            .execute(&pool)
            .await
            .unwrap();
    }
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    let first_page = service
        .admin_list_listings(&ctx, AdminListListingsRequest::new().with_page_size(2))
        .await
        .unwrap();
    let first_ids: Vec<&str> = first_page
        .listings
        .iter()
        .map(|record| record.listing.id.as_str())
        .collect();
    assert_eq!(first_ids, vec!["listing-c", "listing-d"]);
    assert!(first_page.has_more);
    assert_eq!(first_page.next_cursor.as_deref(), Some("listing-d"));

    let second_page = service
        .admin_list_listings(
            &ctx,
            AdminListListingsRequest::new()
                .with_page_size(2)
                .with_cursor(first_page.next_cursor.clone().unwrap_or_default()),
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second_page
        .listings
        .iter()
        .map(|record| record.listing.id.as_str())
        .collect();
    assert_eq!(
        second_ids,
        vec!["listing-a", "listing-b"],
        "the (created_at DESC, id DESC) cursor must resume after listing-d"
    );
    assert!(!second_page.has_more);
    assert_eq!(second_page.next_cursor, None);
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

#[allow(clippy::too_many_arguments)]
async fn insert_listing_scoped(
    pool: &SqlitePool,
    listing_id: &str,
    tenant_id: &str,
    organization_id: &str,
    publisher_id: &str,
    listing_status: &str,
    review_status: &str,
    storefront_visibility: &str,
    deleted_at: Option<&str>,
) {
    let now = Utc::now().to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_application_listing (
            id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key,
            listing_slug, listing_type, pricing_model, listing_status, storefront_visibility,
            review_status, default_locale, content_rating_json, featured_score, download_count,
            rating_count, version, published_at, deleted_at, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(listing_id)
    .bind(tenant_id)
    .bind(organization_id)
    .bind(publisher_id)
    .bind(format!("LN-{listing_id}"))
    .bind(format!("app-{listing_id}"))
    .bind(format!("app.{listing_id}"))
    .bind(format!("slug-{listing_id}"))
    .bind("APP")
    .bind("FREE")
    .bind(listing_status)
    .bind(storefront_visibility)
    .bind(review_status)
    .bind("zh-CN")
    .bind("{}")
    .bind(0)
    .bind(0)
    .bind(0)
    .bind(1)
    .bind(&now)
    .bind(deleted_at)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

async fn walk_admin_listing_ids(
    service: &ListingService<SqlxListingRepository>,
    context: &AppstoreRequestContext,
    request: &AdminListListingsRequest,
) -> Vec<String> {
    let mut cursor = None;
    let mut ids = Vec::new();
    loop {
        let mut page_request = request.clone();
        page_request.cursor = cursor.clone();
        page_request.page_size = Some(2);
        let page = service
            .admin_list_listings(context, page_request)
            .await
            .unwrap();
        ids.extend(page.listings.into_iter().map(|record| record.listing.id.0));
        if !page.has_more {
            break;
        }
        cursor = page.next_cursor;
        assert!(cursor.is_some(), "has_more must carry a next cursor");
    }
    ids
}

#[tokio::test]
async fn listing_summary_aggregates_every_matching_row_across_list_pages() {
    let pool = setup_db().await;
    for (id, status, review, visibility) in [
        ("summary-a", "active", "in_review", "featured"),
        ("summary-b", "active", "approved", "visible"),
        ("summary-c", "draft", "in_review", "visible"),
        ("summary-d", "suspended", "pending", "featured"),
        ("summary-e", "active", "in_review", "hidden"),
        ("summary-f", "active", "approved", "featured"),
    ] {
        insert_listing_scoped(
            &pool,
            id,
            TENANT,
            "org-1",
            "publisher-1",
            status,
            review,
            visibility,
            None,
        )
        .await;
    }
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    let first_page = service
        .admin_list_listings(&ctx, AdminListListingsRequest::new().with_page_size(2))
        .await
        .unwrap();
    assert_eq!(first_page.listings.len(), 2);
    assert!(first_page.has_more);

    let result = service
        .admin_retrieve_listings_summary(&ctx, AdminRetrieveListingsSummaryRequest::new())
        .await
        .unwrap();
    assert_eq!(
        result.operation_id,
        "appstore.listings.admin.summary.retrieve"
    );
    assert_eq!(
        result.summary.total, 6,
        "total covers every row, not one page"
    );
    assert_eq!(result.summary.published, 4);
    assert_eq!(result.summary.in_review, 3);
    assert_eq!(result.summary.featured, 3);
}

#[tokio::test]
async fn listing_summary_respects_inventory_filters_and_matches_the_list_total() {
    let pool = setup_db().await;
    for (id, publisher, status, review, visibility) in [
        (
            "alpha-a",
            "publisher-alpha",
            "active",
            "in_review",
            "featured",
        ),
        (
            "alpha-b",
            "publisher-alpha",
            "active",
            "approved",
            "visible",
        ),
        (
            "alpha-c",
            "publisher-alpha",
            "draft",
            "in_review",
            "featured",
        ),
        (
            "alpha-d",
            "publisher-beta",
            "active",
            "in_review",
            "featured",
        ),
        (
            "beta-e",
            "publisher-alpha",
            "active",
            "in_review",
            "featured",
        ),
    ] {
        insert_listing_scoped(
            &pool, id, TENANT, "org-1", publisher, status, review, visibility, None,
        )
        .await;
    }
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let ctx = operator_ctx();

    let cases = [
        (
            "status_filter",
            AdminRetrieveListingsSummaryRequest::new().with_status_filter("active"),
            AdminListListingsRequest::new().with_status_filter("active"),
            (4, 4, 3, 3),
        ),
        (
            "review_status_filter",
            AdminRetrieveListingsSummaryRequest::new().with_review_status_filter("in_review"),
            AdminListListingsRequest::new().with_review_status_filter("in_review"),
            (4, 3, 4, 4),
        ),
        (
            "publisher_id",
            AdminRetrieveListingsSummaryRequest::new().with_publisher_id("publisher-alpha"),
            AdminListListingsRequest::new().with_publisher_id("publisher-alpha"),
            (4, 3, 3, 3),
        ),
        (
            "q",
            AdminRetrieveListingsSummaryRequest::new().with_q("alpha"),
            AdminListListingsRequest::new().with_q("ALPHA"),
            (4, 3, 3, 3),
        ),
        (
            "combined",
            AdminRetrieveListingsSummaryRequest::new()
                .with_q("alpha")
                .with_publisher_id("publisher-alpha")
                .with_status_filter("active")
                .with_review_status_filter("in_review"),
            AdminListListingsRequest::new()
                .with_q("alpha")
                .with_publisher_id("publisher-alpha")
                .with_status_filter("active")
                .with_review_status_filter("in_review"),
            (1, 1, 1, 1),
        ),
    ];

    for (label, summary_filter, list_filter, expected) in cases {
        let result = service
            .admin_retrieve_listings_summary(&ctx, summary_filter)
            .await
            .unwrap();
        assert_eq!(
            (
                result.summary.total,
                result.summary.published,
                result.summary.in_review,
                result.summary.featured
            ),
            expected,
            "{label} must filter every summary counter"
        );
        let ids = walk_admin_listing_ids(&service, &ctx, &list_filter).await;
        assert_eq!(
            result.summary.total,
            ids.len() as i64,
            "{label}: summary total must equal the list total"
        );
    }
}

#[tokio::test]
async fn listing_summary_is_bound_to_the_resolved_tenant_and_organization() {
    let pool = setup_db().await;
    let rows = [
        (
            "own-a",
            TENANT,
            "org-1",
            "active",
            "in_review",
            "featured",
            None,
        ),
        (
            "own-b", TENANT, "org-1", "draft", "pending", "visible", None,
        ),
        (
            "own-deleted",
            TENANT,
            "org-1",
            "active",
            "in_review",
            "featured",
            Some("2026-01-01T00:00:00.000000000+00:00"),
        ),
        (
            "foreign-org",
            TENANT,
            "org-2",
            "active",
            "in_review",
            "featured",
            None,
        ),
        (
            "foreign-tenant",
            "tenant-2",
            "org-1",
            "active",
            "in_review",
            "featured",
            None,
        ),
        (
            "tenant-global",
            TENANT,
            "0",
            "active",
            "in_review",
            "featured",
            None,
        ),
    ];
    for (id, tenant, organization, status, review, visibility, deleted_at) in rows {
        insert_listing_scoped(
            &pool,
            id,
            tenant,
            organization,
            "publisher-1",
            status,
            review,
            visibility,
            deleted_at,
        )
        .await;
    }
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));

    let own = service
        .admin_retrieve_listings_summary(
            &operator_ctx(),
            AdminRetrieveListingsSummaryRequest::new(),
        )
        .await
        .unwrap();
    assert_eq!(
        (
            own.summary.total,
            own.summary.published,
            own.summary.in_review,
            own.summary.featured
        ),
        (2, 1, 1, 1),
        "only live org-1 rows of the resolved tenant count"
    );
    assert_eq!(
        walk_admin_listing_ids(&service, &operator_ctx(), &AdminListListingsRequest::new())
            .await
            .len(),
        2,
        "the summary scope must match the admin list scope"
    );

    let mut foreign_org = operator_ctx();
    foreign_org.organization_id = "org-2".to_string();
    let foreign_org_summary = service
        .admin_retrieve_listings_summary(&foreign_org, AdminRetrieveListingsSummaryRequest::new())
        .await
        .unwrap();
    assert_eq!(foreign_org_summary.summary.total, 1);

    let mut tenant_scope = operator_ctx();
    tenant_scope.organization_id = "0".to_string();
    let tenant_scope_summary = service
        .admin_retrieve_listings_summary(&tenant_scope, AdminRetrieveListingsSummaryRequest::new())
        .await
        .unwrap();
    assert_eq!(
        tenant_scope_summary.summary.total, 1,
        "the tenant-global sentinel must not widen to every organization"
    );

    let mut foreign_tenant = operator_ctx();
    foreign_tenant.tenant_id = "tenant-2".to_string();
    let foreign_tenant_summary = service
        .admin_retrieve_listings_summary(
            &foreign_tenant,
            AdminRetrieveListingsSummaryRequest::new(),
        )
        .await
        .unwrap();
    assert_eq!(foreign_tenant_summary.summary.total, 1);
}

#[tokio::test]
async fn listing_summary_requires_the_listing_admin_scope() {
    let pool = setup_db().await;
    let service = ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let mut ctx = operator_ctx();
    ctx.permission_scopes.clear();

    let error = service
        .admin_retrieve_listings_summary(&ctx, AdminRetrieveListingsSummaryRequest::new())
        .await
        .unwrap_err();

    assert!(matches!(error, AppstoreServiceError::PermissionDenied(_)));
}
