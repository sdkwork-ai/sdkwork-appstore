//! Backend-admin release read and download-grant tests over the real sqlx
//! repositories.
//!
//! The enterprise-admin console consumes the backend-admin surface, which is
//! distinct from the app-api/storefront surface:
//!
//! - operator reads are gated by `appstore.listings.admin.read` and see every
//!   management state of the tenant (the app-api only exposes published
//!   releases to non-publishers);
//! - the admin download mints a single-use, five-minute grant and returns the
//!   server-signed installer URL in the same response; the URL never comes from
//!   client-side construction;
//! - a draft release, a tenant from another organization, or a deployment with
//!   no storage adapter must not produce a grant row.

use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use sqlx::SqlitePool;

use sdkwork_appstore_release_service::ports::provider::{
    ArtifactUploadResult, PlatformManifest, ReleaseProviderPort,
};
use sdkwork_appstore_release_service::{
    AppstoreRequestContext, CreateAdminDownloadGrantRequest, GrantReason, GrantStatus,
    ListReleaseArtifactsRequest, ListReleasesRequest, ReleaseOperations, ReleaseService,
    RetrieveReleaseRequest,
};
use sdkwork_appstore_repository_sqlx::pool::AppstoreSqlxDb;
use sdkwork_appstore_repository_sqlx::repository::release_repository::SqlxReleaseRepository;

const BASELINE_SQL: &str = include_str!(
    "../../../tests/fixtures/database/sqlite/ddl/baseline/sqlite/0001_appstore_baseline.sql"
);

const TENANT: &str = "100001";
const OTHER_TENANT: &str = "100002";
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

fn admin_ctx() -> AppstoreRequestContext {
    scoped_ctx(
        TENANT,
        vec![ADMIN_READ_SCOPE.to_string(), ADMIN_ACTION_SCOPE.to_string()],
    )
}

fn scoped_ctx(tenant_id: &str, permission_scopes: Vec<String>) -> AppstoreRequestContext {
    AppstoreRequestContext {
        tenant_id: tenant_id.to_string(),
        organization_id: Some("org-1".to_string()),
        user_id: Some("operator-user".to_string()),
        request_id: "req-admin".to_string(),
        permission_scopes,
        role_codes: Vec::new(),
    }
}

async fn insert_release(
    pool: &SqlitePool,
    tenant_id: &str,
    release_id: &str,
    release_no: &str,
    listing_id: &str,
    channel_id: &str,
    version_name: &str,
    version_code: &str,
    release_status: &str,
    created_at: chrono::DateTime<Utc>,
) {
    sqlx::query(
        r#"INSERT INTO appstore_application_release (
            id, tenant_id, organization_id, listing_id, release_no, channel_id,
            version_name, version_code, release_status, manifest_snapshot_json,
            version, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(release_id)
    .bind(tenant_id)
    .bind("org-1")
    .bind(listing_id)
    .bind(release_no)
    .bind(channel_id)
    .bind(version_name)
    .bind(version_code)
    .bind(release_status)
    .bind("{}")
    .bind(1)
    .bind(created_at.to_rfc3339())
    .bind(created_at.to_rfc3339())
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_artifact(
    pool: &SqlitePool,
    tenant_id: &str,
    artifact_id: &str,
    release_id: &str,
    platform: &str,
    artifact_status: &str,
) {
    insert_artifact_created_at(
        pool,
        tenant_id,
        artifact_id,
        release_id,
        platform,
        artifact_status,
        Utc::now(),
    )
    .await;
}

async fn insert_artifact_created_at(
    pool: &SqlitePool,
    tenant_id: &str,
    artifact_id: &str,
    release_id: &str,
    platform: &str,
    artifact_status: &str,
    created_at: chrono::DateTime<Utc>,
) {
    let now = created_at.to_rfc3339();
    sqlx::query(
        r#"INSERT INTO appstore_application_release_artifact (
            id, tenant_id, organization_id, release_id, artifact_no, platform,
            architecture, package_format, artifact_status, drive_node_id,
            file_size_bytes, content_type, checksum_sha256, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
    )
    .bind(artifact_id)
    .bind(tenant_id)
    .bind("org-1")
    .bind(release_id)
    .bind(format!("ART-{artifact_id}"))
    .bind(platform)
    .bind("x86_64")
    .bind("msi")
    .bind(artifact_status)
    .bind(format!("drive-node-{artifact_id}"))
    .bind("1048576")
    .bind("application/octet-stream")
    .bind(format!("checksum-{artifact_id}"))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .unwrap();
}

struct StubProvider {
    url_prefix: String,
}

#[async_trait]
impl ReleaseProviderPort for StubProvider {
    async fn upload_artifact(
        &self,
        _tenant_id: &str,
        _organization_id: &str,
        _file_name: &str,
        _content_type: &str,
        _data: &[u8],
    ) -> Result<ArtifactUploadResult, String> {
        Err("upload is not part of the admin download surface".to_string())
    }

    async fn resolve_platform_manifest(
        &self,
        _tenant_id: &str,
        _app_id: &str,
    ) -> Result<PlatformManifest, String> {
        Err("manifest resolution is not part of the admin download surface".to_string())
    }

    async fn generate_download_url(
        &self,
        _tenant_id: &str,
        drive_node_id: &str,
        expires_in_seconds: i64,
    ) -> Result<String, String> {
        Ok(format!(
            "{}/{drive_node_id}?expires={expires_in_seconds}",
            self.url_prefix
        ))
    }

    async fn validate_drive_node(
        &self,
        _tenant_id: &str,
        _drive_node_id: &str,
    ) -> Result<(), String> {
        Ok(())
    }
}

fn service(pool: &SqlitePool) -> ReleaseService<SqlxReleaseRepository> {
    ReleaseService::new(SqlxReleaseRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )))
    .with_provider(Arc::new(StubProvider {
        url_prefix: "https://downloads.example.com".to_string(),
    }))
}

async fn seed_operator_inventory(pool: &SqlitePool) {
    let now = Utc::now();
    insert_release(
        pool,
        TENANT,
        "release-draft",
        "REL-001",
        "listing-1",
        "channel-stable",
        "1.1.0",
        "1.1.0",
        "draft",
        now - chrono::Duration::minutes(3),
    )
    .await;
    insert_release(
        pool,
        TENANT,
        "release-published",
        "REL-002",
        "listing-1",
        "channel-stable",
        "1.2.0",
        "1.2.0",
        "published",
        now - chrono::Duration::minutes(2),
    )
    .await;
    insert_release(
        pool,
        TENANT,
        "release-retired",
        "REL-003",
        "listing-2",
        "channel-beta",
        "1.3.0",
        "1.3.0",
        "retired",
        now - chrono::Duration::minutes(1),
    )
    .await;
    insert_release(
        pool,
        OTHER_TENANT,
        "release-other-tenant",
        "REL-900",
        "listing-1",
        "channel-stable",
        "9.9.9",
        "9.9.9",
        "published",
        now,
    )
    .await;
}

#[tokio::test]
async fn operator_reads_require_the_admin_read_scope() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    let ctx = scoped_ctx(TENANT, vec![]);

    assert_eq!(
        service(&pool)
            .list_releases(&ctx, ListReleasesRequest::new())
            .await
            .unwrap_err(),
        sdkwork_appstore_release_service::AppstoreServiceError::PermissionDenied(
            "Missing required scope: appstore.listings.admin.read".to_string()
        )
    );
    assert!(matches!(
        service(&pool)
            .retrieve_release_for_admin(&ctx, RetrieveReleaseRequest::new("release-draft"))
            .await,
        Err(sdkwork_appstore_release_service::AppstoreServiceError::PermissionDenied(_))
    ));
    assert!(matches!(
        service(&pool)
            .create_admin_download_grant(&ctx, CreateAdminDownloadGrantRequest::new("artifact-1"))
            .await,
        Err(sdkwork_appstore_release_service::AppstoreServiceError::PermissionDenied(_))
    ));
}

#[tokio::test]
async fn operator_inventory_lists_every_management_state_of_the_tenant() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;

    let result = service(&pool)
        .list_releases(&admin_ctx(), ListReleasesRequest::new())
        .await
        .unwrap();

    let ids: Vec<&str> = result
        .releases
        .iter()
        .map(|release| release.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec!["release-retired", "release-published", "release-draft"],
        "newest first and no foreign tenant leak"
    );
    assert!(!result.has_more);
    assert_eq!(result.next_cursor, None);
}

#[tokio::test]
async fn operator_inventory_applies_server_side_filters() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-windows",
        "release-published",
        "windows",
        "verified",
    )
    .await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-android",
        "release-retired",
        "android",
        "verified",
    )
    .await;

    let by_status = service(&pool)
        .list_releases(
            &admin_ctx(),
            ListReleasesRequest::new().with_release_status("draft"),
        )
        .await
        .unwrap();
    assert_eq!(by_status.releases.len(), 1);
    assert_eq!(by_status.releases[0].id.as_str(), "release-draft");

    let by_listing = service(&pool)
        .list_releases(
            &admin_ctx(),
            ListReleasesRequest::new().with_listing_id("listing-2"),
        )
        .await
        .unwrap();
    assert_eq!(by_listing.releases.len(), 1);
    assert_eq!(by_listing.releases[0].id.as_str(), "release-retired");

    let by_channel = service(&pool)
        .list_releases(
            &admin_ctx(),
            ListReleasesRequest::new().with_channel_id("channel-beta"),
        )
        .await
        .unwrap();
    assert_eq!(by_channel.releases.len(), 1);
    assert_eq!(by_channel.releases[0].id.as_str(), "release-retired");

    let by_platform = service(&pool)
        .list_releases(
            &admin_ctx(),
            ListReleasesRequest::new().with_platform("windows"),
        )
        .await
        .unwrap();
    assert_eq!(by_platform.releases.len(), 1);
    assert_eq!(by_platform.releases[0].id.as_str(), "release-published");

    let by_q = service(&pool)
        .list_releases(&admin_ctx(), ListReleasesRequest::new().with_q("1.2.0"))
        .await
        .unwrap();
    assert_eq!(by_q.releases.len(), 1);
    assert_eq!(by_q.releases[0].id.as_str(), "release-published");

    let rejected = service(&pool)
        .list_releases(
            &admin_ctx(),
            ListReleasesRequest::new().with_release_status("archived"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        rejected,
        sdkwork_appstore_release_service::AppstoreServiceError::ValidationFailed(_)
    ));
}

#[tokio::test]
async fn operator_inventory_pages_with_an_opaque_cursor() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;

    let first = service(&pool)
        .list_releases(&admin_ctx(), ListReleasesRequest::new().with_page_size(2))
        .await
        .unwrap();
    assert_eq!(first.releases.len(), 2);
    assert!(first.has_more);
    let cursor = first
        .next_cursor
        .expect("a truncated page must expose a cursor");

    let second = service(&pool)
        .list_releases(
            &admin_ctx(),
            ListReleasesRequest::new()
                .with_page_size(2)
                .with_cursor(cursor),
        )
        .await
        .unwrap();
    assert_eq!(second.releases.len(), 1);
    assert!(!second.has_more);
    assert_eq!(second.releases[0].id.as_str(), "release-draft");
}

#[tokio::test]
async fn operator_retrieve_sees_draft_and_retired_releases() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;

    for release_id in ["release-draft", "release-retired"] {
        let result = service(&pool)
            .retrieve_release_for_admin(&admin_ctx(), RetrieveReleaseRequest::new(release_id))
            .await
            .unwrap();
        assert_eq!(
            result.release.map(|release| release.id.0),
            Some(release_id.to_string())
        );
    }

    let missing = service(&pool)
        .retrieve_release_for_admin(&admin_ctx(), RetrieveReleaseRequest::new("release-unknown"))
        .await
        .unwrap();
    assert!(missing.release.is_none());
}

#[tokio::test]
async fn artifact_inventory_is_scoped_and_reports_unknown_releases() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-1",
        "release-published",
        "windows",
        "verified",
    )
    .await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-pending",
        "release-published",
        "macos",
        "pending",
    )
    .await;
    insert_artifact(
        &pool,
        OTHER_TENANT,
        "artifact-foreign",
        "release-published",
        "windows",
        "verified",
    )
    .await;

    let result = service(&pool)
        .list_release_artifacts(
            &admin_ctx(),
            ListReleaseArtifactsRequest::new("release-published"),
        )
        .await
        .unwrap();
    let ids: Vec<&str> = result
        .artifacts
        .iter()
        .map(|artifact| artifact.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec!["artifact-pending", "artifact-1"],
        "the artifact inventory defaults to newest first"
    );

    let missing = service(&pool)
        .list_release_artifacts(
            &admin_ctx(),
            ListReleaseArtifactsRequest::new("release-unknown"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        missing,
        sdkwork_appstore_release_service::AppstoreServiceError::NotFound(_)
    ));
}

#[tokio::test]
async fn release_artifacts_default_to_newest_first_with_keyset_cursor() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    let now = Utc::now();
    for (id, platform, minutes_ago) in [
        ("artifact-b", "windows", 30),
        ("artifact-c", "macos", 20),
        ("artifact-a", "linux", 10),
        ("artifact-d", "android", 10),
    ] {
        insert_artifact_created_at(
            &pool,
            TENANT,
            id,
            "release-published",
            platform,
            "verified",
            now - chrono::Duration::minutes(minutes_ago),
        )
        .await;
    }

    let first_page = service(&pool)
        .list_release_artifacts(
            &admin_ctx(),
            ListReleaseArtifactsRequest::new("release-published").with_page_size(2),
        )
        .await
        .unwrap();
    let first_ids: Vec<&str> = first_page
        .artifacts
        .iter()
        .map(|artifact| artifact.id.as_str())
        .collect();
    assert_eq!(
        first_ids,
        vec!["artifact-d", "artifact-a"],
        "newest created_at leads and id breaks the timestamp tie descending"
    );
    assert!(first_page.has_more);
    assert_eq!(first_page.next_cursor.as_deref(), Some("artifact-a"));

    let second_page = service(&pool)
        .list_release_artifacts(
            &admin_ctx(),
            ListReleaseArtifactsRequest::new("release-published")
                .with_page_size(2)
                .with_cursor(first_page.next_cursor.clone().unwrap_or_default()),
        )
        .await
        .unwrap();
    let second_ids: Vec<&str> = second_page
        .artifacts
        .iter()
        .map(|artifact| artifact.id.as_str())
        .collect();
    assert_eq!(second_ids, vec!["artifact-c", "artifact-b"]);
    assert!(!second_page.has_more);
    assert_eq!(second_page.next_cursor, None);
}

#[tokio::test]
async fn admin_download_returns_a_short_lived_single_use_signed_url() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-1",
        "release-published",
        "windows",
        "verified",
    )
    .await;

    let result = service(&pool)
        .create_admin_download_grant(
            &admin_ctx(),
            CreateAdminDownloadGrantRequest::new("artifact-1"),
        )
        .await
        .unwrap();

    assert_eq!(result.grant.grant_reason, GrantReason::Admin);
    assert_eq!(result.grant.grant_status, GrantStatus::Consumed);
    assert!(result.grant.consumed_at.is_some());
    assert_eq!(result.grant.max_download_count, 1);
    assert_eq!(result.grant.download_count, 1);
    assert_eq!(result.grant.user_id.as_deref(), Some("operator-user"));
    assert_eq!(result.grant.tenant_id, TENANT);
    assert_eq!(result.grant.organization_id, "org-1");

    let seconds_to_expiry = (result.grant.expires_at - Utc::now()).num_seconds();
    assert!(
        (0..=300).contains(&seconds_to_expiry),
        "the grant must stay inside the five-minute window, got {seconds_to_expiry}s"
    );
    assert_eq!(
        result.delivery.download_url,
        "https://downloads.example.com/drive-node-artifact-1?expires=300"
    );
    assert_eq!(result.delivery.checksum_sha256, "checksum-artifact-1");
    assert_eq!(result.delivery.platform, "windows");

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appstore_download_grant")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 1, "exactly one auditable grant row must be written");
}

#[tokio::test]
async fn admin_download_refuses_unpublished_releases_and_unverified_artifacts() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-draft",
        "release-draft",
        "windows",
        "verified",
    )
    .await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-pending",
        "release-published",
        "windows",
        "pending",
    )
    .await;

    let draft = service(&pool)
        .create_admin_download_grant(
            &admin_ctx(),
            CreateAdminDownloadGrantRequest::new("artifact-draft"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        draft,
        sdkwork_appstore_release_service::AppstoreServiceError::InvalidState(_)
    ));

    let unverified = service(&pool)
        .create_admin_download_grant(
            &admin_ctx(),
            CreateAdminDownloadGrantRequest::new("artifact-pending"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        unverified,
        sdkwork_appstore_release_service::AppstoreServiceError::InvalidState(_)
    ));

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appstore_download_grant")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        rows, 0,
        "no grant row may be written for a refused download"
    );
}

#[tokio::test]
async fn admin_download_without_a_storage_adapter_writes_no_grant() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-1",
        "release-published",
        "windows",
        "verified",
    )
    .await;

    let no_provider = ReleaseService::new(SqlxReleaseRepository::new(AppstoreSqlxDb::sqlite(
        pool.clone(),
    )));
    let error = no_provider
        .create_admin_download_grant(
            &admin_ctx(),
            CreateAdminDownloadGrantRequest::new("artifact-1"),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        sdkwork_appstore_release_service::AppstoreServiceError::Internal(_)
    ));

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM appstore_download_grant")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn operator_inventory_and_retrieve_are_scoped_to_the_authenticated_organization() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    let foreign_ctx = AppstoreRequestContext {
        organization_id: Some("org-2".to_string()),
        ..admin_ctx()
    };

    let foreign_list = service(&pool)
        .list_releases(&foreign_ctx, ListReleasesRequest::new())
        .await
        .unwrap();
    assert!(foreign_list.releases.is_empty());
    assert!(!foreign_list.has_more);

    let foreign_retrieve = service(&pool)
        .retrieve_release_for_admin(&foreign_ctx, RetrieveReleaseRequest::new("release-published"))
        .await
        .unwrap();
    assert!(foreign_retrieve.release.is_none());

    let own_list = service(&pool)
        .list_releases(&admin_ctx(), ListReleasesRequest::new())
        .await
        .unwrap();
    assert_eq!(own_list.releases.len(), 3);
    let own_retrieve = service(&pool)
        .retrieve_release_for_admin(&admin_ctx(), RetrieveReleaseRequest::new("release-published"))
        .await
        .unwrap();
    assert_eq!(
        own_retrieve.release.map(|release| release.id.0),
        Some("release-published".to_string())
    );
}

#[tokio::test]
async fn artifact_inventory_and_download_grant_are_organization_scoped() {
    let pool = setup_db().await;
    seed_operator_inventory(&pool).await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-owned",
        "release-published",
        "windows",
        "verified",
    )
    .await;
    insert_artifact(
        &pool,
        TENANT,
        "artifact-other-org",
        "release-published",
        "macos",
        "verified",
    )
    .await;
    sqlx::query(
        "UPDATE appstore_application_release_artifact SET organization_id = 'org-2' WHERE id = 'artifact-other-org'",
    )
    .execute(&pool)
    .await
    .unwrap();

    let own_ids: Vec<String> = service(&pool)
        .list_release_artifacts(
            &admin_ctx(),
            ListReleaseArtifactsRequest::new("release-published"),
        )
        .await
        .unwrap()
        .artifacts
        .into_iter()
        .map(|artifact| artifact.id.0)
        .collect();
    assert_eq!(own_ids, vec!["artifact-owned".to_string()]);

    let mut foreign = admin_ctx();
    foreign.organization_id = Some("org-2".to_string());
    let foreign_artifacts = service(&pool)
        .list_release_artifacts(
            &foreign,
            ListReleaseArtifactsRequest::new("release-published"),
        )
        .await;
    assert!(
        foreign_artifacts.is_err(),
        "a foreign organization must not enumerate this release's artifacts"
    );

    let foreign_grant = service(&pool)
        .create_admin_download_grant(
            &foreign,
            CreateAdminDownloadGrantRequest::new("artifact-owned"),
        )
        .await;
    assert!(
        foreign_grant.is_err(),
        "a foreign organization must not mint a grant for this artifact"
    );

    let own_grant = service(&pool)
        .create_admin_download_grant(
            &admin_ctx(),
            CreateAdminDownloadGrantRequest::new("artifact-owned"),
        )
        .await
        .unwrap();
    assert_eq!(own_grant.grant.artifact_id.0, "artifact-owned");
}
