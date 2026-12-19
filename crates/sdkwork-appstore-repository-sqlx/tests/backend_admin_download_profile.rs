//! Backend-admin download profile tests over the real sqlx repositories.
//!
//! The storefront download detail page (`/app/{appId}`) renders the operator's
//! mobile-app and mini-program scan targets. These tests pin the properties the
//! operator surface depends on:
//!
//! - a read of an application that was never configured reports "empty", not an
//!   error and not a fabricated row;
//! - a write is a full replace: it validates both targets, records the acting
//!   operator, and bumps the version;
//! - an empty target clears the code instead of storing an empty string;
//! - the write is tenant-scoped and requires the operator scope.

use sqlx::SqlitePool;

use sdkwork_appstore_listing_service::{
    AdminRetrieveAppDownloadProfileRequest, AdminUpdateAppDownloadProfileRequest,
    AppstoreRequestContext, ListingOperations, ListingRepositoryPort, ListingService,
};
use sdkwork_appstore_repository_sqlx::pool::AppstoreSqlxDb;
use sdkwork_appstore_repository_sqlx::repository::listing_repository::SqlxListingRepository;

const BASELINE_SQL: &str = include_str!(
    "../../../tests/fixtures/database/sqlite/ddl/baseline/sqlite/0001_appstore_baseline.sql"
);

const TENANT: &str = "100001";
const ADMIN_SCOPE: &str = "appstore.listings.admin";

async fn setup_db() -> SqlitePool {
    let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
    for stmt in BASELINE_SQL.split(';') {
        let stmt = stmt.trim();
        if !stmt.is_empty() {
            sqlx::query(stmt).execute(&pool).await.unwrap();
        }
    }
    insert_application(&pool, "app-download-1").await;
    pool
}

fn service(pool: &SqlitePool) -> ListingService<SqlxListingRepository> {
    ListingService::new(SqlxListingRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )))
}

fn operator_ctx() -> AppstoreRequestContext {
    AppstoreRequestContext {
        tenant_id: TENANT.to_string(),
        organization_id: "org-1".to_string(),
        user_id: "operator-user".to_string(),
        request_id: "req-download-profile".to_string(),
        trace_id: Some("trace-download-profile".to_string()),
        permission_scopes: vec![ADMIN_SCOPE.to_string()],
        role_codes: Vec::new(),
    }
}

async fn insert_application(pool: &SqlitePool, app_id: &str) {
    sqlx::query(
        r#"INSERT INTO appstore_application (
            id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug,
            display_name, default_locale, app_type, runtime_family, runtime_framework,
            app_status, distribution_status, review_status, monetization_mode,
            created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(app_id)
    .bind(TENANT)
    .bind("org-1")
    .bind("publisher-1")
    .bind(format!("AN-{app_id}"))
    .bind(format!("{app_id}.key"))
    .bind(format!("{app_id}.slug"))
    .bind("Download Target App")
    .bind("zh-CN")
    .bind("APP_REACT")
    .bind("desktop")
    .bind("react")
    .bind("active")
    .bind("active")
    .bind("approved")
    .bind("FREE")
    .bind("2026-12-14T00:00:00Z")
    .bind("2026-12-14T00:00:00Z")
    .execute(pool)
    .await
    .unwrap();
}

fn update_request(app_id: &str) -> AdminUpdateAppDownloadProfileRequest {
    let mut request = AdminUpdateAppDownloadProfileRequest::new(app_id);
    request.mobile_app_qr_url = Some("https://appstore.sdkwork.com/m/app-download-1".to_string());
    request.miniprogram_qr_url =
        Some("https://appstore.sdkwork.com/mp/miniprogram-wechat/app-download-1".to_string());
    request.miniprogram_platform_code = Some("wechat".to_string());
    request
}

#[tokio::test]
async fn retrieve_without_a_stored_profile_is_empty() {
    let pool = setup_db().await;
    let service = service(&pool);

    let result = service
        .admin_retrieve_app_download_profile(
            &operator_ctx(),
            AdminRetrieveAppDownloadProfileRequest::new("app-download-1"),
        )
        .await
        .expect("retrieve succeeds");

    assert!(result.profile.is_none());
}

#[tokio::test]
async fn update_stores_targets_and_bumps_the_version() {
    let pool = setup_db().await;
    let service = service(&pool);

    let first = service
        .admin_update_app_download_profile(&operator_ctx(), update_request("app-download-1"))
        .await
        .expect("first update succeeds");
    assert_eq!(first.profile.version, 1);
    assert_eq!(first.profile.updated_by.as_deref(), Some("operator-user"));
    assert_eq!(
        first.profile.mobile_app_qr_url.as_deref(),
        Some("https://appstore.sdkwork.com/m/app-download-1")
    );
    assert_eq!(
        first.profile.miniprogram_platform_code.as_deref(),
        Some("wechat")
    );

    let second_request = update_request("app-download-1");
    let second = service
        .admin_update_app_download_profile(&operator_ctx(), second_request)
        .await
        .expect("second update succeeds");
    assert_eq!(second.profile.version, 2);
    assert_eq!(second.profile.id, first.profile.id);

    let stored = service
        .admin_retrieve_app_download_profile(
            &operator_ctx(),
            AdminRetrieveAppDownloadProfileRequest::new("app-download-1"),
        )
        .await
        .expect("retrieve succeeds")
        .profile
        .expect("profile exists");
    assert_eq!(stored.version, 2);
    assert_eq!(stored.miniprogram_qr_url, second.profile.miniprogram_qr_url);
}

#[tokio::test]
async fn empty_targets_clear_stored_codes() {
    let pool = setup_db().await;
    let service = service(&pool);

    service
        .admin_update_app_download_profile(&operator_ctx(), update_request("app-download-1"))
        .await
        .expect("seed write succeeds");

    let mut cleared = AdminUpdateAppDownloadProfileRequest::new("app-download-1");
    cleared.mobile_app_qr_url = Some("   ".to_string());
    cleared.miniprogram_qr_url = Some(String::new());
    cleared.miniprogram_platform_code = Some(String::new());
    let result = service
        .admin_update_app_download_profile(&operator_ctx(), cleared)
        .await
        .expect("clear succeeds");

    assert_eq!(result.profile.mobile_app_qr_url, None);
    assert_eq!(result.profile.miniprogram_qr_url, None);
    assert_eq!(result.profile.miniprogram_platform_code, None);
    assert_eq!(result.profile.version, 2);
}

#[tokio::test]
async fn invalid_targets_are_rejected_before_any_write() {
    let pool = setup_db().await;
    let service = service(&pool);

    let mut relative = update_request("app-download-1");
    relative.mobile_app_qr_url = Some("/m/app-download-1".to_string());
    let error = service
        .admin_update_app_download_profile(&operator_ctx(), relative)
        .await
        .expect_err("relative target is rejected");
    assert!(matches!(
        error,
        sdkwork_appstore_listing_service::AppstoreServiceError::ValidationFailed(_)
    ));

    let mut unknown_platform = update_request("app-download-1");
    unknown_platform.miniprogram_platform_code = Some("telegram".to_string());
    let error = service
        .admin_update_app_download_profile(&operator_ctx(), unknown_platform)
        .await
        .expect_err("unknown platform is rejected");
    assert!(matches!(
        error,
        sdkwork_appstore_listing_service::AppstoreServiceError::ValidationFailed(_)
    ));

    let mut platform_without_url = update_request("app-download-1");
    platform_without_url.miniprogram_qr_url = None;
    let error = service
        .admin_update_app_download_profile(&operator_ctx(), platform_without_url)
        .await
        .expect_err("platform without url is rejected");
    assert!(matches!(
        error,
        sdkwork_appstore_listing_service::AppstoreServiceError::ValidationFailed(_)
    ));

    let stored = service
        .admin_retrieve_app_download_profile(
            &operator_ctx(),
            AdminRetrieveAppDownloadProfileRequest::new("app-download-1"),
        )
        .await
        .expect("retrieve succeeds");
    assert!(stored.profile.is_none(), "rejected writes store nothing");
}

#[tokio::test]
async fn unknown_application_is_not_found() {
    let pool = setup_db().await;
    let service = service(&pool);

    let error = service
        .admin_update_app_download_profile(&operator_ctx(), update_request("app-missing"))
        .await
        .expect_err("unknown application is rejected");
    assert!(matches!(
        error,
        sdkwork_appstore_listing_service::AppstoreServiceError::NotFound(_)
    ));
}

#[tokio::test]
async fn reads_and_writes_require_the_operator_scope() {
    let pool = setup_db().await;
    let service = service(&pool);
    let mut context = operator_ctx();
    context.permission_scopes = vec!["appstore.listings.read".to_string()];

    let read_error = service
        .admin_retrieve_app_download_profile(
            &context,
            AdminRetrieveAppDownloadProfileRequest::new("app-download-1"),
        )
        .await
        .expect_err("read without scope is rejected");
    assert!(matches!(
        read_error,
        sdkwork_appstore_listing_service::AppstoreServiceError::PermissionDenied(_)
    ));

    let write_error = service
        .admin_update_app_download_profile(&context, update_request("app-download-1"))
        .await
        .expect_err("write without scope is rejected");
    assert!(matches!(
        write_error,
        sdkwork_appstore_listing_service::AppstoreServiceError::PermissionDenied(_)
    ));
}

#[tokio::test]
async fn profiles_are_tenant_scoped() {
    let pool = setup_db().await;
    let service = service(&pool);

    service
        .admin_update_app_download_profile(&operator_ctx(), update_request("app-download-1"))
        .await
        .expect("write succeeds");

    let mut other_tenant = operator_ctx();
    other_tenant.tenant_id = "100002".to_string();
    let error = service
        .admin_retrieve_app_download_profile(
            &other_tenant,
            AdminRetrieveAppDownloadProfileRequest::new("app-download-1"),
        )
        .await
        .expect_err("another tenant cannot see or resolve the application");
    assert!(matches!(
        error,
        sdkwork_appstore_listing_service::AppstoreServiceError::NotFound(_)
    ));
}

#[tokio::test]
async fn profiles_are_organization_scoped_even_for_a_same_tenant_app() {
    let pool = setup_db().await;
    let service = service(&pool);
    service
        .admin_update_app_download_profile(&operator_ctx(), update_request("app-download-1"))
        .await
        .expect("owner organization write succeeds");

    let repository = SqlxListingRepository::new(AppstoreSqlxDb::sqlite(pool.clone()));
    let owner = operator_ctx();
    let original = repository
        .find_app_download_profile(&owner, "app-download-1")
        .await
        .expect("owner read")
        .expect("owner profile");

    let mut foreign = operator_ctx();
    foreign.organization_id = "org-2".to_string();
    assert!(repository
        .find_app_download_profile(&foreign, "app-download-1")
        .await
        .expect("foreign read remains a query")
        .is_none());
    assert!(repository
        .find_app_distribution(&foreign, "app-download-1")
        .await
        .expect("foreign distribution read remains a query")
        .is_none());
    assert!(repository
        .find_app_by_key(&foreign, "app-download-1.key")
        .await
        .expect("foreign app-key read remains a query")
        .is_none());

    let mut overwrite = original.clone();
    overwrite.mobile_app_qr_url = Some("https://foreign.invalid/replaced".to_string());
    let error = repository
        .upsert_app_download_profile(&foreign, &overwrite)
        .await
        .expect_err("a foreign organization cannot take over the conflict row");
    assert!(matches!(
        error,
        sdkwork_appstore_listing_service::AppstoreServiceError::PermissionDenied(_)
    ));

    let after = repository
        .find_app_download_profile(&owner, "app-download-1")
        .await
        .expect("owner reread")
        .expect("owner profile remains");
    assert_eq!(after.mobile_app_qr_url, original.mobile_app_qr_url);
    assert_eq!(after.organization_id, "org-1");
}
