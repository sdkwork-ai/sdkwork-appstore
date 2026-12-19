//! Default ordering for backend-admin list queries over the real sqlx
//! repositories.
//!
//! Operators expect the newest record first when no explicit sort is
//! configured: `created_at DESC, id DESC` with a matching keyset cursor.
//! Admin-configured order (`sort_order`) and the featured-slot time window keep
//! their own semantics.

use chrono::{Duration, Utc};
use sqlx::SqlitePool;

use sdkwork_appstore_catalog_service::context::AppstoreRequestContext as CatalogContext;
use sdkwork_appstore_catalog_service::ports::repository::CatalogRepositoryPort;
use sdkwork_appstore_catalog_service::{CatalogOperations, CatalogService, CollectionsListRequest};
use sdkwork_appstore_market_service::context::AppstoreRequestContext as MarketContext;
use sdkwork_appstore_market_service::ports::repository::MarketRepositoryPort;
use sdkwork_appstore_moderation_service::context::AppstoreRequestContext as ModerationContext;
use sdkwork_appstore_moderation_service::domain::models::{
    ModerationAppealId, ModerationDecisionId, ModerationReviewId,
};
use sdkwork_appstore_moderation_service::ports::repository::ModerationRepositoryPort;
use sdkwork_appstore_publisher_service::context::AppstoreRequestContext as PublisherContext;
use sdkwork_appstore_publisher_service::ports::repository::PublisherRepositoryPort;
use sdkwork_appstore_repository_sqlx::pool::AppstoreSqlxDb;
use sdkwork_appstore_repository_sqlx::repository::catalog_repository::SqlxCatalogRepository;
use sdkwork_appstore_repository_sqlx::repository::market_repository::SqlxMarketRepository;
use sdkwork_appstore_repository_sqlx::repository::moderation_repository::SqlxModerationRepository;
use sdkwork_appstore_repository_sqlx::repository::publisher_repository::SqlxPublisherRepository;

const TENANT: &str = "100001";

const BASELINE_SQL: &str = include_str!(
    "../../../tests/fixtures/database/sqlite/ddl/baseline/sqlite/0001_appstore_baseline.sql"
);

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

fn appstore_db(pool: &SqlitePool) -> AppstoreSqlxDb {
    AppstoreSqlxDb::sqlite(pool.clone())
}

fn stamp(offset_minutes: i64) -> String {
    (Utc::now() + Duration::minutes(offset_minutes)).to_rfc3339()
}

fn publisher_context() -> PublisherContext {
    PublisherContext {
        tenant_id: TENANT.to_string(),
        organization_id: "0".to_string(),
        user_id: "tester".to_string(),
        request_id: "req-order".to_string(),
        trace_id: None,
        permission_scopes: Vec::new(),
        role_codes: Vec::new(),
    }
}

async fn insert_collection(pool: &SqlitePool, id: &str, created_at: &str, status: &str) {
    sqlx::query(
        r#"INSERT INTO appstore_catalog_collection (
            id, tenant_id, collection_code, collection_type, collection_status,
            audience_scope, sort_order, created_at, updated_at
        ) VALUES (?, ?, ?, 'editorial', ?, 'public', 0, ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(format!("code-{id}"))
    .bind(status)
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_publisher(pool: &SqlitePool, id: &str, created_at: &str) {
    sqlx::query(
        r#"INSERT INTO appstore_publisher (
            id, tenant_id, organization_id, publisher_no, publisher_type, display_name,
            publisher_status, verification_status, owner_user_id, version,
            created_at, updated_at
        ) VALUES (?, ?, '0', ?, 'individual', ?, 'active', 'unverified', ?, 1, ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(format!("PUB-{id}"))
    .bind(format!("Publisher {id}"))
    .bind(format!("owner-{id}"))
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_channel(pool: &SqlitePool, id: &str, created_at: &str, status: &str) {
    sqlx::query(
        r#"INSERT INTO appstore_market_channel (
            id, tenant_id, organization_id, channel_code, channel_type, provider,
            channel_status, created_at, updated_at
        ) VALUES (?, ?, '0', ?, 'APPLE_APP_STORE', 'test-provider', ?, ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(format!("channel-{id}"))
    .bind(status)
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_market_release(pool: &SqlitePool, id: &str, release_id: &str, created_at: &str) {
    sqlx::query(
        r#"INSERT INTO appstore_market_release (
            id, tenant_id, organization_id, app_id, listing_id, release_id, channel_id,
            market_release_no, market_status, created_at, updated_at
        ) VALUES (?, ?, '0', 'app-1', 'listing-1', ?, ?, ?, 'draft', ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(release_id)
    .bind(format!("channel-{id}"))
    .bind(format!("MR-{id}"))
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_review(pool: &SqlitePool, id: &str, created_at: &str, status: &str) {
    sqlx::query(
        r#"INSERT INTO appstore_moderation_review (
            id, tenant_id, organization_id, submission_id, review_no, review_status,
            priority, queue_code, created_at, updated_at
        ) VALUES (?, ?, '0', ?, ?, ?, 'normal', 'default', ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(format!("submission-{id}"))
    .bind(format!("review-{id}"))
    .bind(status)
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_appeal(pool: &SqlitePool, id: &str, created_at: &str, status: &str) {
    // `submitted_at` is deliberately constant: the default order is the row's
    // creation time, not a separate mutable business timestamp.
    sqlx::query(
        r#"INSERT INTO appstore_moderation_appeal (
            id, tenant_id, organization_id, decision_id, review_id, appeal_no,
            appellant_user_id, appeal_reason, appeal_status, submitted_at,
            created_at, updated_at
        ) VALUES (?, ?, '0', 'decision-1', 'review-1', ?, 'appellant-1', 'reason',
                  ?, '2025-01-01T00:00:00+00:00', ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(format!("appeal-{id}"))
    .bind(status)
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_publisher_listing(
    pool: &SqlitePool,
    id: &str,
    publisher_id: &str,
    created_at: &str,
) {
    sqlx::query(
        r#"INSERT INTO appstore_application_listing (
            id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key,
            listing_slug, listing_type, pricing_model, listing_status, storefront_visibility,
            review_status, default_locale, content_rating_json, featured_score, download_count,
            rating_count, version, published_at, created_at, updated_at
        ) VALUES (?, ?, '0', ?, ?, ?, ?, ?, 'APP', 'FREE', 'active', 'visible', 'approved',
                  'zh-CN', '{}', 0, 0, 0, 1, ?, ?, ?)"#,
    )
    .bind(id)
    .bind(TENANT)
    .bind(publisher_id)
    .bind(format!("LN-{id}"))
    .bind(format!("app-{id}"))
    .bind(format!("app.{id}"))
    .bind(format!("slug-{id}"))
    .bind(created_at)
    .bind(created_at)
    .bind(created_at)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn admin_collections_default_to_newest_first_with_tiebreak_and_keyset() {
    let pool = setup_db().await;
    let repo = SqlxCatalogRepository::new(appstore_db(&pool));
    let ctx = CatalogContext::tenant_scoped(TENANT, "req-order");

    insert_collection(&pool, "coll-b", &stamp(-30), "draft").await;
    insert_collection(&pool, "coll-c", &stamp(-20), "published").await;
    insert_collection(&pool, "coll-a", &stamp(-10), "draft").await;
    insert_collection(&pool, "coll-d", &stamp(-10), "draft").await;
    insert_collection(&pool, "coll-z", &stamp(-5), "archived").await;

    let first = repo.find_collections(&ctx, None, 2).await.unwrap();
    let first_ids: Vec<&str> = first.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        first_ids,
        vec!["coll-d", "coll-a"],
        "newest created_at leads, id breaks the tie descending, archived is excluded"
    );

    let second = repo
        .find_collections(&ctx, Some(first.last().unwrap().id.as_str()), 2)
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["coll-c", "coll-b"],
        "the collection keyset resumes after the (created_at DESC, id DESC) cursor"
    );
}

#[tokio::test]
async fn admin_publishers_default_to_newest_first_with_tiebreak_and_keyset() {
    let pool = setup_db().await;
    let repo = SqlxPublisherRepository::new(appstore_db(&pool));
    let ctx = publisher_context();

    insert_publisher(&pool, "pub-b", &stamp(-30)).await;
    insert_publisher(&pool, "pub-c", &stamp(-20)).await;
    insert_publisher(&pool, "pub-a", &stamp(-10)).await;
    insert_publisher(&pool, "pub-d", &stamp(-10)).await;
    insert_publisher(&pool, "pub-z", &stamp(-5)).await;
    sqlx::query("UPDATE appstore_publisher SET deleted_at = created_at WHERE id = 'pub-z'")
        .execute(&pool)
        .await
        .unwrap();

    let first = repo.list_publishers(&ctx, None, 2).await.unwrap();
    let first_ids: Vec<&str> = first.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(
        first_ids,
        vec!["pub-d", "pub-a"],
        "newest created_at leads, id breaks the tie descending, deleted rows stay hidden"
    );

    let second = repo
        .list_publishers(&ctx, Some(first.last().unwrap().id.as_str()), 2)
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["pub-c", "pub-b"],
        "the publisher keyset resumes after the (created_at DESC, id DESC) cursor"
    );
}

#[tokio::test]
async fn market_channels_default_to_newest_first_with_filtered_keyset() {
    let pool = setup_db().await;
    let repo = SqlxMarketRepository::new(appstore_db(&pool));
    let ctx = MarketContext::tenant_scoped(TENANT, "req-order");

    insert_channel(&pool, "chan-b", &stamp(-30), "active").await;
    insert_channel(&pool, "chan-c", &stamp(-20), "active").await;
    insert_channel(&pool, "chan-a", &stamp(-10), "active").await;
    insert_channel(&pool, "chan-d", &stamp(-10), "active").await;
    insert_channel(&pool, "chan-z", &stamp(-5), "suspended").await;

    let unfiltered = repo.list_channels(&ctx, None, None, 2).await.unwrap();
    let unfiltered_ids: Vec<&str> = unfiltered.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        unfiltered_ids,
        vec!["chan-z", "chan-d"],
        "the unfiltered default also sorts newest first"
    );

    let first = repo
        .list_channels(&ctx, Some("active"), None, 2)
        .await
        .unwrap();
    let first_ids: Vec<&str> = first.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(first_ids, vec!["chan-d", "chan-a"]);

    let second = repo
        .list_channels(
            &ctx,
            Some("active"),
            Some(first.last().unwrap().id.as_str()),
            2,
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["chan-c", "chan-b"],
        "the channel status filter and cursor must compose"
    );
}

#[tokio::test]
async fn market_releases_default_to_newest_first_with_filtered_keyset() {
    let pool = setup_db().await;
    let repo = SqlxMarketRepository::new(appstore_db(&pool));
    let ctx = MarketContext::tenant_scoped(TENANT, "req-order");

    insert_market_release(&pool, "rel-b", "release-1", &stamp(-30)).await;
    insert_market_release(&pool, "rel-c", "release-1", &stamp(-20)).await;
    insert_market_release(&pool, "rel-a", "release-1", &stamp(-10)).await;
    insert_market_release(&pool, "rel-d", "release-1", &stamp(-10)).await;
    insert_market_release(&pool, "rel-z", "release-2", &stamp(-5)).await;

    let unfiltered = repo
        .list_releases(&ctx, None, None, None, None, 2)
        .await
        .unwrap();
    let unfiltered_ids: Vec<&str> = unfiltered.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        unfiltered_ids,
        vec!["rel-z", "rel-d"],
        "the unfiltered default also sorts newest first"
    );

    let first = repo
        .list_releases(&ctx, Some("release-1"), None, None, None, 2)
        .await
        .unwrap();
    let first_ids: Vec<&str> = first.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(first_ids, vec!["rel-d", "rel-a"]);

    let second = repo
        .list_releases(
            &ctx,
            Some("release-1"),
            None,
            None,
            Some(first.last().unwrap().id.as_str()),
            2,
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["rel-c", "rel-b"],
        "the market release filter and cursor must compose"
    );
}

#[tokio::test]
async fn moderation_queue_defaults_to_newest_first_with_filtered_keyset() {
    let pool = setup_db().await;
    let repo = SqlxModerationRepository::new(appstore_db(&pool));
    let ctx = ModerationContext::tenant_scoped(TENANT, "req-order");

    insert_review(&pool, "rev-b", &stamp(-30), "pending").await;
    insert_review(&pool, "rev-c", &stamp(-20), "pending").await;
    insert_review(&pool, "rev-a", &stamp(-10), "pending").await;
    insert_review(&pool, "rev-d", &stamp(-10), "pending").await;
    insert_review(&pool, "rev-z", &stamp(-5), "approved").await;

    let unfiltered = repo.list_reviews(&ctx, None, None, 2).await.unwrap();
    let unfiltered_ids: Vec<&str> = unfiltered.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        unfiltered_ids,
        vec!["rev-z", "rev-d"],
        "the moderation queue defaults to newest first"
    );
    let mut foreign = ctx.clone();
    foreign.organization_id = Some("org-2".to_string());
    assert!(repo
        .list_reviews(&foreign, None, None, 10)
        .await
        .unwrap()
        .is_empty());
    let review_id = ModerationReviewId::new("rev-b");
    assert!(repo
        .find_review_by_id(&ctx, &review_id)
        .await
        .unwrap()
        .is_some());
    assert!(repo
        .find_review_by_id(&foreign, &review_id)
        .await
        .unwrap()
        .is_none());
    assert!(repo
        .find_review_by_submission(&foreign, "submission-rev-b")
        .await
        .unwrap()
        .is_none());
    sqlx::query(
        r#"INSERT INTO appstore_moderation_decision (
            id, tenant_id, organization_id, review_id, decision_no, decision_type,
            decision_status, decided_by, decided_at, payload_snapshot_json, created_at
        ) VALUES ('decision-scope', ?, '0', 'rev-b', 'DEC-SCOPE', 'APPROVE',
                  'final', 'moderator', '2025-01-01T00:00:00+00:00', '{}',
                  '2025-01-01T00:00:00+00:00')"#,
    )
    .bind(TENANT)
    .execute(&pool)
    .await
    .expect("seed moderation decision");
    let decision_id = ModerationDecisionId::new("decision-scope");
    assert!(repo
        .find_decision_by_id(&ctx, &decision_id)
        .await
        .unwrap()
        .is_some());
    assert!(repo
        .find_decision_by_id(&foreign, &decision_id)
        .await
        .unwrap()
        .is_none());
    assert_eq!(
        repo.find_decisions_by_review(&ctx, &review_id)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(repo
        .find_decisions_by_review(&foreign, &review_id)
        .await
        .unwrap()
        .is_empty());

    let first = repo
        .list_reviews(&ctx, Some("pending"), None, 2)
        .await
        .unwrap();
    let first_ids: Vec<&str> = first.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(first_ids, vec!["rev-d", "rev-a"]);

    let second = repo
        .list_reviews(
            &ctx,
            Some("pending"),
            Some(first.last().unwrap().id.as_str()),
            2,
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["rev-c", "rev-b"],
        "the review status filter and cursor must compose"
    );
}

#[tokio::test]
async fn moderation_appeals_default_to_newest_first_with_filtered_keyset() {
    let pool = setup_db().await;
    let repo = SqlxModerationRepository::new(appstore_db(&pool));
    let ctx = ModerationContext::tenant_scoped(TENANT, "req-order");

    insert_appeal(&pool, "appeal-b", &stamp(-30), "pending").await;
    insert_appeal(&pool, "appeal-c", &stamp(-20), "pending").await;
    insert_appeal(&pool, "appeal-a", &stamp(-10), "pending").await;
    insert_appeal(&pool, "appeal-d", &stamp(-10), "pending").await;
    insert_appeal(&pool, "appeal-z", &stamp(-5), "approved").await;

    let unfiltered = repo.list_appeals(&ctx, None, None, 2).await.unwrap();
    let unfiltered_ids: Vec<&str> = unfiltered.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(
        unfiltered_ids,
        vec!["appeal-z", "appeal-d"],
        "the appeal list defaults to newest created_at first"
    );
    let mut foreign = ctx.clone();
    foreign.organization_id = Some("org-2".to_string());
    assert!(repo
        .list_appeals(&foreign, None, None, 10)
        .await
        .unwrap()
        .is_empty());
    let appeal_id = ModerationAppealId::new("appeal-b");
    assert!(repo
        .find_appeal_by_id(&ctx, &appeal_id)
        .await
        .unwrap()
        .is_some());
    assert!(repo
        .find_appeal_by_id(&foreign, &appeal_id)
        .await
        .unwrap()
        .is_none());

    let first = repo
        .list_appeals(&ctx, Some("pending"), None, 2)
        .await
        .unwrap();
    let first_ids: Vec<&str> = first.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(first_ids, vec!["appeal-d", "appeal-a"]);

    let second = repo
        .list_appeals(
            &ctx,
            Some("pending"),
            Some(first.last().unwrap().id.as_str()),
            2,
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["appeal-c", "appeal-b"],
        "the appeal status filter and cursor must compose"
    );
}

#[tokio::test]
async fn featured_slots_keep_their_start_time_window_order() {
    let pool = setup_db().await;
    let repo = SqlxCatalogRepository::new(appstore_db(&pool));
    let ctx = CatalogContext::tenant_scoped(TENANT, "req-order");
    let created_at = stamp(0);

    for (id, starts_at) in [
        ("slot-b", stamp(-30)),
        ("slot-c", stamp(-20)),
        ("slot-a", stamp(-10)),
        ("slot-d", stamp(-10)),
    ] {
        sqlx::query(
            r#"INSERT INTO appstore_catalog_featured_slot (
                id, tenant_id, slot_code, listing_id, slot_status, audience_scope,
                platform_scope, region_scope_json, starts_at, ends_at, created_at, updated_at
            ) VALUES (?, ?, ?, 'listing-1', 'active', 'public', 'ALL', '[]', ?, ?, ?, ?)"#,
        )
        .bind(id)
        .bind(TENANT)
        .bind(format!("slot-code-{id}"))
        .bind(&starts_at)
        .bind(stamp(60))
        .bind(&created_at)
        .bind(&created_at)
        .execute(&pool)
        .await
        .unwrap();
    }

    let slots = repo.find_featured_slots(&ctx).await.unwrap();
    let slot_ids: Vec<&str> = slots.iter().map(|slot| slot.id.as_str()).collect();
    assert_eq!(
        slot_ids,
        vec!["slot-d", "slot-a", "slot-c", "slot-b"],
        "featured keeps its configured starts_at window order with an id tie-breaker"
    );
}

#[tokio::test]
async fn shared_storefront_collections_also_default_to_newest_first() {
    let pool = setup_db().await;
    let service = CatalogService::new(SqlxCatalogRepository::new(appstore_db(&pool)));
    let ctx = CatalogContext::tenant_scoped(TENANT, "req-storefront");

    insert_collection(&pool, "shop-coll-b", &stamp(-30), "published").await;
    insert_collection(&pool, "shop-coll-c", &stamp(-20), "published").await;
    insert_collection(&pool, "shop-coll-a", &stamp(-10), "published").await;
    insert_collection(&pool, "shop-coll-d", &stamp(-10), "published").await;
    // Public filtering must still apply before the shared read decides a page.
    insert_collection(&pool, "shop-coll-z", &stamp(-5), "draft").await;

    let first = service
        .collections_list(&ctx, CollectionsListRequest::new().with_page_size(2))
        .await
        .unwrap();
    let first_ids: Vec<&str> = first
        .collections
        .iter()
        .map(|entry| entry.collection.id.as_str())
        .collect();
    assert_eq!(
        first_ids,
        vec!["shop-coll-d", "shop-coll-a"],
        "the app-api/storefront collections read shares newest-first ordering"
    );
    assert!(first.has_more);

    let second = service
        .collections_list(
            &ctx,
            CollectionsListRequest::new()
                .with_page_size(2)
                .with_cursor(first.next_cursor.clone().unwrap_or_default()),
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second
        .collections
        .iter()
        .map(|entry| entry.collection.id.as_str())
        .collect();
    assert_eq!(
        second_ids,
        vec!["shop-coll-c", "shop-coll-b"],
        "the shared collections cursor must resume after the newest-first tuple"
    );
    assert!(!second.has_more);
}

#[tokio::test]
async fn publisher_analytics_listings_default_to_newest_first_with_filtered_keyset() {
    let pool = setup_db().await;
    let repo = SqlxCatalogRepository::new(appstore_db(&pool));
    let ctx = CatalogContext::tenant_scoped(TENANT, "req-order");

    insert_publisher_listing(&pool, "analytics-b", "publisher-1", &stamp(-30)).await;
    insert_publisher_listing(&pool, "analytics-c", "publisher-1", &stamp(-20)).await;
    insert_publisher_listing(&pool, "analytics-a", "publisher-1", &stamp(-10)).await;
    insert_publisher_listing(&pool, "analytics-d", "publisher-1", &stamp(-10)).await;
    insert_publisher_listing(&pool, "analytics-z", "publisher-2", &stamp(-5)).await;
    insert_publisher_listing(&pool, "analytics-deleted", "publisher-1", &stamp(-1)).await;
    sqlx::query(
        "UPDATE appstore_application_listing SET deleted_at = created_at WHERE id = 'analytics-deleted'",
    )
    .execute(&pool)
    .await
    .unwrap();

    let first = repo
        .list_publisher_listing_metrics(&ctx, "publisher-1", None, None, None, 2)
        .await
        .unwrap();
    let first_ids: Vec<&str> = first.iter().map(|item| item.listing_id.as_str()).collect();
    assert_eq!(
        first_ids,
        vec!["analytics-d", "analytics-a"],
        "publisher analytics defaults to newest created_at, with id breaking the tie"
    );

    // A non-empty date window exercises the filter binds that precede the
    // five-bind cursor tuple; left-joined rows without metrics stay visible.
    let second = repo
        .list_publisher_listing_metrics(
            &ctx,
            "publisher-1",
            Some("2025-01-01"),
            Some("2099-01-01"),
            Some("analytics-a"),
            2,
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second.iter().map(|item| item.listing_id.as_str()).collect();
    assert_eq!(
        second_ids,
        vec!["analytics-c", "analytics-b"],
        "the publisher analytics cursor must resume after the newest-first tuple"
    );
}
