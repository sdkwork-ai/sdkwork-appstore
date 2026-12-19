use crate::pool::AppstoreSqlxDb;

use crate::executor::AppstoreTransaction;
use crate::repository::operator_action::insert_operator_action_tx;

use crate::db::columns::{
    columns_csv, APPSTORE_DOWNLOAD_GRANT_COLUMNS, APPSTORE_RELEASE_ARTIFACT_COLUMNS,
    APPSTORE_RELEASE_CHANNEL_COLUMNS, APPSTORE_RELEASE_COLUMNS, APPSTORE_RELEASE_ROLLOUT_COLUMNS,
};
use crate::db::rows::{
    DownloadGrantRow, ReleaseArtifactRow, ReleaseChannelRow, ReleaseNoteLocalizationRow,
    ReleaseRolloutRow, ReleaseRow,
};
use crate::mapper::row_mapper::{
    map_artifact_domain_to_row, map_artifact_row_to_domain, map_grant_domain_to_row,
    map_grant_row_to_domain, map_release_channel_row_to_domain, map_release_domain_to_row,
    map_release_note_row_to_domain, map_release_row_to_domain, map_rollout_domain_to_row,
    map_rollout_row_to_domain,
};

use sdkwork_appstore_authorization::operator_action::OperatorAction;
use sdkwork_appstore_release_service::context::AppstoreRequestContext;
use sdkwork_appstore_release_service::domain::models::{
    ArtifactId, DownloadGrant, DownloadGrantId, Release, ReleaseArtifact, ReleaseChannel,
    ReleaseChannelId, ReleaseId, ReleaseNoteLocalization, ReleaseRollout,
};
use sdkwork_appstore_release_service::error::AppstoreServiceError;
use sdkwork_appstore_release_service::ports::repository::{
    DownloadGrantFilter, ReleaseListFilter, ReleaseRepositoryPort,
};

/// The release listing queries join the channel table, so every selected
/// column must carry the release alias or Postgres rejects the ambiguous `id`.
fn release_columns_aliased(alias: &str) -> String {
    APPSTORE_RELEASE_COLUMNS
        .iter()
        .map(|column| format!("{alias}.{column}"))
        .collect::<Vec<_>>()
        .join(", ")
}

const INSERT_RELEASE_SQL: &str = r#"INSERT INTO appstore_application_release (
    id, tenant_id, organization_id, listing_id, release_no, channel_id,
    version_name, version_code, build_number, release_status, minimum_os_version,
    release_notes_default_locale, manifest_snapshot_json, submitted_at, approved_at,
    published_at, retired_at, version, created_at, updated_at
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#;

const INSERT_ARTIFACT_SQL: &str = r#"INSERT INTO appstore_application_release_artifact (
    id, tenant_id, organization_id, release_id, artifact_no, platform,
    architecture, package_format, artifact_status, drive_node_id, media_resource_id,
    file_size_bytes, content_type, checksum_sha256, signature_snapshot_json,
    sbom_ref, provenance_ref, min_os_version, created_at, updated_at
) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#;

#[derive(Debug, Clone)]
pub struct SqlxReleaseRepository {
    db: AppstoreSqlxDb,
}

impl SqlxReleaseRepository {
    pub fn new(db: AppstoreSqlxDb) -> Self {
        Self { db }
    }

    /// Writes one release row (optimistic `version` guard) inside `transaction`.
    async fn write_release_row(
        &self,
        transaction: &mut AppstoreTransaction<'_>,
        context: &AppstoreRequestContext,
        release: &Release,
    ) -> Result<(), AppstoreServiceError> {
        let (release_status, manifest_snapshot_json) = map_release_domain_to_row(release);

        let result = self
            .db
            .query(
                r#"UPDATE appstore_application_release SET
                listing_id = ?, release_no = ?, channel_id = ?, version_name = ?,
                version_code = ?, build_number = ?, release_status = ?, minimum_os_version = ?,
                release_notes_default_locale = ?, manifest_snapshot_json = ?, submitted_at = ?,
                approved_at = ?, published_at = ?, retired_at = ?, version = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ? AND version = ?"#,
            )
            .bind(&release.listing_id)
            .bind(&release.release_no)
            .bind(release.channel_id.as_str())
            .bind(&release.version_name)
            .bind(&release.version_code)
            .bind(&release.build_number)
            .bind(&release_status)
            .bind(&release.minimum_os_version)
            .bind(&release.release_notes_default_locale)
            .bind(&manifest_snapshot_json)
            .bind(release.submitted_at)
            .bind(release.approved_at)
            .bind(release.published_at)
            .bind(release.retired_at)
            .bind(release.version)
            .bind(release.updated_at)
            .bind(release.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(release.version - 1)
            .execute_tx(transaction)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        if result.rows_affected() == 0 {
            return Err(AppstoreServiceError::Conflict(
                "Release was modified by another request".to_string(),
            ));
        }

        Ok(())
    }

    /// Inserts or updates one rollout row inside `transaction`.
    async fn write_rollout_row(
        &self,
        transaction: &mut AppstoreTransaction<'_>,
        context: &AppstoreRequestContext,
        rollout: &ReleaseRollout,
        is_update: bool,
    ) -> Result<(), AppstoreServiceError> {
        let (rollout_strategy, rollout_status, region_filter_json, device_filter_json) =
            map_rollout_domain_to_row(rollout);

        let query = if is_update {
            self.db
                .query(
                    r#"UPDATE appstore_application_release_rollout SET
                rollout_strategy = ?, rollout_status = ?, target_percentage = ?,
                current_percentage = ?, region_filter_json = ?, device_filter_json = ?,
                started_at = ?, completed_at = ?, paused_at = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ?"#,
                )
                .bind(&rollout_strategy)
                .bind(&rollout_status)
                .bind(rollout.target_percentage)
                .bind(rollout.current_percentage)
                .bind(&region_filter_json)
                .bind(&device_filter_json)
                .bind(rollout.started_at)
                .bind(rollout.completed_at)
                .bind(rollout.paused_at)
                .bind(rollout.updated_at)
                .bind(&rollout.id)
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
        } else {
            self.db
                .query(
                    r#"INSERT INTO appstore_application_release_rollout (
                id, tenant_id, organization_id, release_id, rollout_strategy, rollout_status,
                target_percentage, current_percentage, region_filter_json, device_filter_json,
                started_at, completed_at, paused_at, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                )
                .bind(&rollout.id)
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(rollout.release_id.as_str())
                .bind(&rollout_strategy)
                .bind(&rollout_status)
                .bind(rollout.target_percentage)
                .bind(rollout.current_percentage)
                .bind(&region_filter_json)
                .bind(&device_filter_json)
                .bind(rollout.started_at)
                .bind(rollout.completed_at)
                .bind(rollout.paused_at)
                .bind(rollout.created_at)
                .bind(rollout.updated_at)
        };

        query
            .execute_tx(transaction)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }

    /// Writes one download-grant row inside `transaction`.
    async fn write_grant_row(
        &self,
        transaction: &mut AppstoreTransaction<'_>,
        context: &AppstoreRequestContext,
        grant: &DownloadGrant,
    ) -> Result<(), AppstoreServiceError> {
        let (grant_status, grant_reason) = map_grant_domain_to_row(grant);

        self.db
            .query(
                r#"UPDATE appstore_download_grant SET
                grant_status = ?, grant_reason = ?, expires_at = ?, consumed_at = ?,
                download_count = ?, max_download_count = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ?"#,
            )
            .bind(&grant_status)
            .bind(&grant_reason)
            .bind(grant.expires_at)
            .bind(grant.consumed_at)
            .bind(grant.download_count)
            .bind(grant.max_download_count)
            .bind(grant.updated_at)
            .bind(grant.id.as_str())
            .bind(&context.tenant_id)
            .execute_tx(transaction)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }
}

#[async_trait::async_trait]
impl ReleaseRepositoryPort for SqlxReleaseRepository {
    async fn find_channel_by_code(
        &self,
        context: &AppstoreRequestContext,
        channel_code: &str,
    ) -> Result<Option<ReleaseChannel>, AppstoreServiceError> {
        let row = self.db.query_as::< ReleaseChannelRow>(&format!(
            r#"SELECT {} FROM appstore_application_release_channel WHERE tenant_id = ? AND channel_code = ?"#,
            columns_csv(APPSTORE_RELEASE_CHANNEL_COLUMNS)
        ))
        .bind(&context.tenant_id)
        .bind(channel_code)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_release_channel_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_release_by_id(
        &self,
        context: &AppstoreRequestContext,
        release_id: &ReleaseId,
    ) -> Result<Option<Release>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ReleaseRow>(&format!(
            r#"SELECT {} FROM appstore_application_release WHERE id = ? AND tenant_id = ?
               AND (? IS NULL OR organization_id = ?)"#,
                columns_csv(APPSTORE_RELEASE_COLUMNS)
            ))
            .bind(release_id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&context.organization_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_release_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_release_by_no(
        &self,
        context: &AppstoreRequestContext,
        release_no: &str,
    ) -> Result<Option<Release>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ReleaseRow>(&format!(
                r#"SELECT {} FROM appstore_application_release WHERE tenant_id = ? AND release_no = ?
                   AND (? IS NULL OR organization_id = ?)"#,
                columns_csv(APPSTORE_RELEASE_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&context.organization_id)
            .bind(release_no)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_release_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_latest_published_release(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        channel_id: &ReleaseChannelId,
    ) -> Result<Option<Release>, AppstoreServiceError> {
        let row = self.db.query_as::< ReleaseRow>(&format!(
            r#"SELECT {} FROM appstore_application_release
            WHERE tenant_id = ? AND listing_id = ? AND channel_id = ? AND release_status = 'published'
            ORDER BY published_at DESC LIMIT 1"#,
            columns_csv(APPSTORE_RELEASE_COLUMNS)
        ))
        .bind(&context.tenant_id)
        .bind(listing_id)
        .bind(channel_id.as_str())
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_release_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_latest_release_by_channel_code(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        channel_code: &str,
    ) -> Result<Option<Release>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ReleaseRow>(&format!(
                r#"SELECT {} FROM appstore_application_release r
            INNER JOIN appstore_application_release_channel c ON r.channel_id = c.id
            WHERE r.tenant_id = ? AND r.listing_id = ? AND c.channel_code = ?
            ORDER BY r.version DESC LIMIT 1"#,
                release_columns_aliased("r")
            ))
            .bind(&context.tenant_id)
            .bind(listing_id)
            .bind(channel_code)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_release_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_releases_by_channel_code(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        channel_code: &str,
    ) -> Result<Vec<Release>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<ReleaseRow>(&format!(
                r#"SELECT {} FROM appstore_application_release r
            INNER JOIN appstore_application_release_channel c ON r.channel_id = c.id
            WHERE r.tenant_id = ? AND r.listing_id = ? AND c.channel_code = ?"#,
                release_columns_aliased("r")
            ))
            .bind(&context.tenant_id)
            .bind(listing_id)
            .bind(channel_code)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_release_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_releases_filtered(
        &self,
        context: &AppstoreRequestContext,
        filter: &ReleaseListFilter,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Release>, AppstoreServiceError> {
        let organization_id = context
            .organization_id
            .clone()
            .unwrap_or_else(|| "0".to_string());
        let mut sql = format!(
            r#"SELECT {} FROM appstore_application_release
               WHERE tenant_id = ? AND organization_id = ?"#,
            columns_csv(APPSTORE_RELEASE_COLUMNS)
        );
        if filter.release_status.is_some() {
            sql.push_str(" AND release_status = ?");
        }
        if filter.listing_id.is_some() {
            sql.push_str(" AND listing_id = ?");
        }
        if filter.channel_id.is_some() {
            sql.push_str(" AND channel_id = ?");
        }
        if filter.platform.is_some() {
            sql.push_str(
                " AND EXISTS (SELECT 1 FROM appstore_application_release_artifact a WHERE a.tenant_id = appstore_application_release.tenant_id AND a.release_id = appstore_application_release.id AND a.platform = ?)",
            );
        }
        let like_pattern = filter.q.as_ref().map(|q| format!("%{}%", q.to_lowercase()));
        if like_pattern.is_some() {
            sql.push_str(
                " AND (LOWER(version_name) LIKE ? OR LOWER(version_code) LIKE ? OR LOWER(release_no) LIKE ?)",
            );
        }
        if cursor.is_some() {
            sql.push_str(
                " AND (created_at < (SELECT c.created_at FROM appstore_application_release c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) OR (created_at = (SELECT c.created_at FROM appstore_application_release c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) AND id < ?))",
            );
        }
        // Newest first with the id as the tie-breaker: two releases created in
        // the same transaction still page deterministically.
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");

        let mut query = self
            .db
            .query_as::<ReleaseRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(&organization_id);
        if let Some(status) = &filter.release_status {
            query = query.bind(status);
        }
        if let Some(listing_id) = &filter.listing_id {
            query = query.bind(listing_id);
        }
        if let Some(channel_id) = &filter.channel_id {
            query = query.bind(channel_id);
        }
        if let Some(platform) = &filter.platform {
            query = query.bind(platform);
        }
        if let Some(pattern) = &like_pattern {
            query = query.bind(pattern).bind(pattern).bind(pattern);
        }
        if let Some(cursor_id) = cursor {
            query = query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(&organization_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(&organization_id)
                .bind(cursor_id);
        }
        let rows = query
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_release_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_release(
        &self,
        context: &AppstoreRequestContext,
        release: &Release,
    ) -> Result<(), AppstoreServiceError> {
        let (release_status, manifest_snapshot_json) = map_release_domain_to_row(release);

        self.db
            .query(INSERT_RELEASE_SQL)
            .bind(release.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&release.listing_id)
            .bind(&release.release_no)
            .bind(release.channel_id.as_str())
            .bind(&release.version_name)
            .bind(&release.version_code)
            .bind(&release.build_number)
            .bind(&release_status)
            .bind(&release.minimum_os_version)
            .bind(&release.release_notes_default_locale)
            .bind(&manifest_snapshot_json)
            .bind(release.submitted_at)
            .bind(release.approved_at)
            .bind(release.published_at)
            .bind(release.retired_at)
            .bind(release.version)
            .bind(release.created_at)
            .bind(release.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn insert_release_with_artifacts(
        &self,
        context: &AppstoreRequestContext,
        release: &Release,
        artifacts: &[ReleaseArtifact],
    ) -> Result<(), AppstoreServiceError> {
        let mut transaction =
            self.db.begin().await.map_err(|error| {
                AppstoreServiceError::Internal(format!("Database error: {error}"))
            })?;
        let (release_status, manifest_snapshot_json) = map_release_domain_to_row(release);

        self.db
            .query(INSERT_RELEASE_SQL)
            .bind(release.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&release.listing_id)
            .bind(&release.release_no)
            .bind(release.channel_id.as_str())
            .bind(&release.version_name)
            .bind(&release.version_code)
            .bind(&release.build_number)
            .bind(&release_status)
            .bind(&release.minimum_os_version)
            .bind(&release.release_notes_default_locale)
            .bind(&manifest_snapshot_json)
            .bind(release.submitted_at)
            .bind(release.approved_at)
            .bind(release.published_at)
            .bind(release.retired_at)
            .bind(release.version)
            .bind(release.created_at)
            .bind(release.updated_at)
            .execute_tx(&mut transaction)
            .await
            .map_err(|error| AppstoreServiceError::Internal(format!("Database error: {error}")))?;

        for artifact in artifacts {
            let (artifact_status, signature_snapshot_json) = map_artifact_domain_to_row(artifact);
            self.db
                .query(INSERT_ARTIFACT_SQL)
                .bind(artifact.id.as_str())
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(artifact.release_id.as_str())
                .bind(&artifact.artifact_no)
                .bind(&artifact.platform)
                .bind(&artifact.architecture)
                .bind(&artifact.package_format)
                .bind(&artifact_status)
                .bind(&artifact.drive_node_id)
                .bind(&artifact.media_resource_id)
                .bind(&artifact.file_size_bytes)
                .bind(&artifact.content_type)
                .bind(&artifact.checksum_sha256)
                .bind(&signature_snapshot_json)
                .bind(&artifact.sbom_ref)
                .bind(&artifact.provenance_ref)
                .bind(&artifact.min_os_version)
                .bind(artifact.created_at)
                .bind(artifact.updated_at)
                .execute_tx(&mut transaction)
                .await
                .map_err(|error| {
                    AppstoreServiceError::Internal(format!("Database error: {error}"))
                })?;
        }

        transaction
            .commit()
            .await
            .map_err(|error| AppstoreServiceError::Internal(format!("Database error: {error}")))
    }

    async fn update_release(
        &self,
        context: &AppstoreRequestContext,
        release: &Release,
    ) -> Result<(), AppstoreServiceError> {
        let (release_status, manifest_snapshot_json) = map_release_domain_to_row(release);

        let result = self
            .db
            .query(
                r#"UPDATE appstore_application_release SET
                listing_id = ?, release_no = ?, channel_id = ?, version_name = ?,
                version_code = ?, build_number = ?, release_status = ?, minimum_os_version = ?,
                release_notes_default_locale = ?, manifest_snapshot_json = ?, submitted_at = ?,
                approved_at = ?, published_at = ?, retired_at = ?, version = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ? AND version = ?"#,
            )
            .bind(&release.listing_id)
            .bind(&release.release_no)
            .bind(release.channel_id.as_str())
            .bind(&release.version_name)
            .bind(&release.version_code)
            .bind(&release.build_number)
            .bind(&release_status)
            .bind(&release.minimum_os_version)
            .bind(&release.release_notes_default_locale)
            .bind(&manifest_snapshot_json)
            .bind(release.submitted_at)
            .bind(release.approved_at)
            .bind(release.published_at)
            .bind(release.retired_at)
            .bind(release.version)
            .bind(release.updated_at)
            .bind(release.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(release.version - 1)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        if result.rows_affected() == 0 {
            return Err(AppstoreServiceError::Conflict(
                "Release was modified by another request".to_string(),
            ));
        }

        Ok(())
    }

    async fn find_release_notes(
        &self,
        context: &AppstoreRequestContext,
        release_id: &ReleaseId,
        locale: &str,
    ) -> Result<Option<ReleaseNoteLocalization>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ReleaseNoteLocalizationRow>(
                r#"SELECT id, tenant_id, organization_id, release_id, locale, release_notes,
                created_at, updated_at
            FROM appstore_application_release_note_localization
            WHERE tenant_id = ? AND release_id = ? AND locale = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(release_id.as_str())
            .bind(locale)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_release_note_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_release_notes(
        &self,
        context: &AppstoreRequestContext,
        notes: &ReleaseNoteLocalization,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(
                r#"INSERT INTO appstore_application_release_note_localization (
                id, tenant_id, organization_id, release_id, locale, release_notes,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(&notes.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(notes.release_id.as_str())
            .bind(&notes.locale)
            .bind(&notes.release_notes)
            .bind(notes.created_at)
            .bind(notes.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_release_notes(
        &self,
        context: &AppstoreRequestContext,
        notes: &ReleaseNoteLocalization,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(
                r#"UPDATE appstore_application_release_note_localization
            SET release_notes = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ?"#,
            )
            .bind(&notes.release_notes)
            .bind(notes.updated_at)
            .bind(&notes.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_artifact_by_id(
        &self,
        context: &AppstoreRequestContext,
        artifact_id: &ArtifactId,
    ) -> Result<Option<ReleaseArtifact>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ReleaseArtifactRow>(&format!(
                r#"SELECT {} FROM appstore_application_release_artifact WHERE id = ? AND tenant_id = ?
                   AND (? IS NULL OR organization_id = ?)"#,
                columns_csv(APPSTORE_RELEASE_ARTIFACT_COLUMNS)
            ))
            .bind(artifact_id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&context.organization_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_artifact_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_artifacts_by_release(
        &self,
        context: &AppstoreRequestContext,
        release_id: &ReleaseId,
    ) -> Result<Vec<ReleaseArtifact>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<ReleaseArtifactRow>(&format!(
                r#"SELECT {} FROM appstore_application_release_artifact WHERE release_id = ? AND tenant_id = ?
                   AND (? IS NULL OR organization_id = ?)"#,
                columns_csv(APPSTORE_RELEASE_ARTIFACT_COLUMNS)
            ))
            .bind(release_id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&context.organization_id)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_artifact_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_artifacts_by_release_page(
        &self,
        context: &AppstoreRequestContext,
        release_id: &ReleaseId,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<ReleaseArtifact>, AppstoreServiceError> {
        let mut sql = format!(
            r#"SELECT {} FROM appstore_application_release_artifact
               WHERE tenant_id = ? AND release_id = ?
                 AND (? IS NULL OR organization_id = ?)"#,
            columns_csv(APPSTORE_RELEASE_ARTIFACT_COLUMNS)
        );
        if cursor.is_some() {
            sql.push_str(
                " AND (created_at < (SELECT c.created_at FROM appstore_application_release_artifact c WHERE c.id = ? AND c.tenant_id = ?) OR (created_at = (SELECT c.created_at FROM appstore_application_release_artifact c WHERE c.id = ? AND c.tenant_id = ?) AND id < ?))",
            );
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");

        let mut query = self
            .db
            .query_as::<ReleaseArtifactRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(release_id.as_str())
            .bind(&context.organization_id)
            .bind(&context.organization_id);
        if let Some(cursor_id) = cursor {
            query = query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id);
        }
        let rows = query
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_artifact_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_artifact_by_composite(
        &self,
        context: &AppstoreRequestContext,
        release_id: &ReleaseId,
        platform: &str,
        architecture: &str,
        package_format: &str,
    ) -> Result<Option<ReleaseArtifact>, AppstoreServiceError> {
        let row = self.db.query_as::< ReleaseArtifactRow>(&format!(
            r#"SELECT {} FROM appstore_application_release_artifact
            WHERE tenant_id = ? AND release_id = ? AND platform = ? AND architecture = ? AND package_format = ?"#,
            columns_csv(APPSTORE_RELEASE_ARTIFACT_COLUMNS)
        ))
        .bind(&context.tenant_id)
        .bind(release_id.as_str())
        .bind(platform)
        .bind(architecture)
        .bind(package_format)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_artifact_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_artifact(
        &self,
        context: &AppstoreRequestContext,
        artifact: &ReleaseArtifact,
    ) -> Result<(), AppstoreServiceError> {
        let (artifact_status, signature_snapshot_json) = map_artifact_domain_to_row(artifact);

        self.db
            .query(INSERT_ARTIFACT_SQL)
            .bind(artifact.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(artifact.release_id.as_str())
            .bind(&artifact.artifact_no)
            .bind(&artifact.platform)
            .bind(&artifact.architecture)
            .bind(&artifact.package_format)
            .bind(&artifact_status)
            .bind(&artifact.drive_node_id)
            .bind(&artifact.media_resource_id)
            .bind(&artifact.file_size_bytes)
            .bind(&artifact.content_type)
            .bind(&artifact.checksum_sha256)
            .bind(&signature_snapshot_json)
            .bind(&artifact.sbom_ref)
            .bind(&artifact.provenance_ref)
            .bind(&artifact.min_os_version)
            .bind(artifact.created_at)
            .bind(artifact.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_rollout_by_release(
        &self,
        context: &AppstoreRequestContext,
        release_id: &ReleaseId,
    ) -> Result<Option<ReleaseRollout>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ReleaseRolloutRow>(&format!(
                r#"SELECT {} FROM appstore_application_release_rollout WHERE tenant_id = ? AND release_id = ?"#,
                columns_csv(APPSTORE_RELEASE_ROLLOUT_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(release_id.as_str())
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_rollout_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_rollout(
        &self,
        context: &AppstoreRequestContext,
        rollout: &ReleaseRollout,
    ) -> Result<(), AppstoreServiceError> {
        let (rollout_strategy, rollout_status, region_filter_json, device_filter_json) =
            map_rollout_domain_to_row(rollout);

        self.db
            .query(
                r#"INSERT INTO appstore_application_release_rollout (
                id, tenant_id, organization_id, release_id, rollout_strategy, rollout_status,
                target_percentage, current_percentage, region_filter_json, device_filter_json,
                started_at, completed_at, paused_at, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(&rollout.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(rollout.release_id.as_str())
            .bind(&rollout_strategy)
            .bind(&rollout_status)
            .bind(rollout.target_percentage)
            .bind(rollout.current_percentage)
            .bind(&region_filter_json)
            .bind(&device_filter_json)
            .bind(rollout.started_at)
            .bind(rollout.completed_at)
            .bind(rollout.paused_at)
            .bind(rollout.created_at)
            .bind(rollout.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_rollout(
        &self,
        context: &AppstoreRequestContext,
        rollout: &ReleaseRollout,
    ) -> Result<(), AppstoreServiceError> {
        let (rollout_strategy, rollout_status, region_filter_json, device_filter_json) =
            map_rollout_domain_to_row(rollout);

        self.db
            .query(
                r#"UPDATE appstore_application_release_rollout SET
                rollout_strategy = ?, rollout_status = ?, target_percentage = ?,
                current_percentage = ?, region_filter_json = ?, device_filter_json = ?,
                started_at = ?, completed_at = ?, paused_at = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ?"#,
            )
            .bind(&rollout_strategy)
            .bind(&rollout_status)
            .bind(rollout.target_percentage)
            .bind(rollout.current_percentage)
            .bind(&region_filter_json)
            .bind(&device_filter_json)
            .bind(rollout.started_at)
            .bind(rollout.completed_at)
            .bind(rollout.paused_at)
            .bind(rollout.updated_at)
            .bind(&rollout.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_grant_by_id(
        &self,
        context: &AppstoreRequestContext,
        grant_id: &DownloadGrantId,
    ) -> Result<Option<DownloadGrant>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<DownloadGrantRow>(&format!(
                r#"SELECT {} FROM appstore_download_grant
                   WHERE id = ? AND tenant_id = ? AND organization_id = ?"#,
                columns_csv(APPSTORE_DOWNLOAD_GRANT_COLUMNS)
            ))
            .bind(grant_id.as_str())
            .bind(&context.tenant_id)
            .bind(context.organization_id.as_deref().unwrap_or("0"))
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_grant_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_grant(
        &self,
        context: &AppstoreRequestContext,
        grant: &DownloadGrant,
    ) -> Result<(), AppstoreServiceError> {
        let (grant_status, grant_reason) = map_grant_domain_to_row(grant);

        self.db
            .query(
                r#"INSERT INTO appstore_download_grant (
                id, tenant_id, organization_id, grant_no, listing_id, release_id,
                artifact_id, user_id, grant_status, grant_reason, expires_at, consumed_at,
                download_count, max_download_count, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(grant.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&grant.grant_no)
            .bind(&grant.listing_id)
            .bind(grant.release_id.as_str())
            .bind(grant.artifact_id.as_str())
            .bind(&grant.user_id)
            .bind(&grant_status)
            .bind(&grant_reason)
            .bind(grant.expires_at)
            .bind(grant.consumed_at)
            .bind(grant.download_count)
            .bind(grant.max_download_count)
            .bind(grant.created_at)
            .bind(grant.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_grant(
        &self,
        context: &AppstoreRequestContext,
        grant: &DownloadGrant,
    ) -> Result<(), AppstoreServiceError> {
        let (grant_status, grant_reason) = map_grant_domain_to_row(grant);

        self.db
            .query(
                r#"UPDATE appstore_download_grant SET
                grant_status = ?, grant_reason = ?, expires_at = ?, consumed_at = ?,
                download_count = ?, max_download_count = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ?"#,
            )
            .bind(&grant_status)
            .bind(&grant_reason)
            .bind(grant.expires_at)
            .bind(grant.consumed_at)
            .bind(grant.download_count)
            .bind(grant.max_download_count)
            .bind(grant.updated_at)
            .bind(grant.id.as_str())
            .bind(&context.tenant_id)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_release_with_operator_action(
        &self,
        context: &AppstoreRequestContext,
        release: &Release,
        action: &OperatorAction,
    ) -> Result<(), AppstoreServiceError> {
        let mut transaction = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        self.write_release_row(&mut transaction, context, release)
            .await?;
        insert_operator_action_tx(
            &self.db,
            &mut transaction,
            &context.tenant_id,
            context.organization_id.as_deref().unwrap_or("0"),
            action,
        )
        .await
        .map_err(AppstoreServiceError::Internal)?;
        transaction
            .commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }

    async fn upsert_rollout_with_operator_action(
        &self,
        context: &AppstoreRequestContext,
        rollout: &ReleaseRollout,
        is_update: bool,
        action: &OperatorAction,
    ) -> Result<(), AppstoreServiceError> {
        let mut transaction = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        self.write_rollout_row(&mut transaction, context, rollout, is_update)
            .await?;
        insert_operator_action_tx(
            &self.db,
            &mut transaction,
            &context.tenant_id,
            context.organization_id.as_deref().unwrap_or("0"),
            action,
        )
        .await
        .map_err(AppstoreServiceError::Internal)?;
        transaction
            .commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }

    async fn update_grant_with_operator_action(
        &self,
        context: &AppstoreRequestContext,
        grant: &DownloadGrant,
        action: &OperatorAction,
    ) -> Result<(), AppstoreServiceError> {
        let mut transaction = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        self.write_grant_row(&mut transaction, context, grant)
            .await?;
        insert_operator_action_tx(
            &self.db,
            &mut transaction,
            &context.tenant_id,
            context.organization_id.as_deref().unwrap_or("0"),
            action,
        )
        .await
        .map_err(AppstoreServiceError::Internal)?;
        transaction
            .commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }

    async fn find_download_grants_filtered(
        &self,
        context: &AppstoreRequestContext,
        filter: &DownloadGrantFilter,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<DownloadGrant>, AppstoreServiceError> {
        let organization_id = context
            .organization_id
            .clone()
            .unwrap_or_else(|| "0".to_string());
        let mut sql = format!(
            r#"SELECT {} FROM appstore_download_grant
               WHERE tenant_id = ? AND organization_id = ?"#,
            columns_csv(APPSTORE_DOWNLOAD_GRANT_COLUMNS)
        );
        if filter.grant_status.is_some() {
            sql.push_str(" AND grant_status = ?");
        }
        if filter.listing_id.is_some() {
            sql.push_str(" AND listing_id = ?");
        }
        if filter.release_id.is_some() {
            sql.push_str(" AND release_id = ?");
        }
        if filter.artifact_id.is_some() {
            sql.push_str(" AND artifact_id = ?");
        }
        if filter.user_id.is_some() {
            sql.push_str(" AND user_id = ?");
        }
        if cursor.is_some() {
            // Keyset on (created_at DESC, id DESC): the cursor row's own
            // ordering tuple is resolved in SQL so the page never drifts.
            sql.push_str(
                " AND (created_at < (SELECT c.created_at FROM appstore_download_grant c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?)
                   OR (created_at = (SELECT c.created_at FROM appstore_download_grant c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) AND id < ?))",
            );
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");

        let mut query = self
            .db
            .query_as::<DownloadGrantRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(&organization_id);
        if let Some(status) = filter.grant_status.as_deref() {
            query = query.bind(status);
        }
        if let Some(listing_id) = filter.listing_id.as_deref() {
            query = query.bind(listing_id);
        }
        if let Some(release_id) = filter.release_id.as_deref() {
            query = query.bind(release_id);
        }
        if let Some(artifact_id) = filter.artifact_id.as_deref() {
            query = query.bind(artifact_id);
        }
        if let Some(user_id) = filter.user_id.as_deref() {
            query = query.bind(user_id);
        }
        if let Some(cursor_id) = cursor {
            query = query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(&organization_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(&organization_id)
                .bind(cursor_id);
        }
        let rows = query
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        rows.into_iter()
            .map(map_grant_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn consume_grant_atomically(
        &self,
        context: &AppstoreRequestContext,
        grant_id: &DownloadGrantId,
        user_id: &str,
    ) -> Result<Option<DownloadGrant>, AppstoreServiceError> {
        let now = chrono::Utc::now();
        let result = self
            .db
            .query(
                r#"UPDATE appstore_download_grant SET
                    download_count = download_count + 1,
                    grant_status = CASE
                        WHEN download_count + 1 >= max_download_count THEN 'consumed'
                        ELSE grant_status
                    END,
                    consumed_at = CASE
                        WHEN download_count + 1 >= max_download_count THEN ?
                        ELSE consumed_at
                    END,
                    updated_at = ?
                WHERE id = ? AND tenant_id = ? AND organization_id = ?
                  AND (? = '' OR user_id = ?)
                  AND grant_status = 'active'
                  AND download_count < max_download_count
                  AND expires_at > ?"#,
            )
            .bind(now)
            .bind(now)
            .bind(grant_id.as_str())
            .bind(&context.tenant_id)
            .bind(context.organization_id.as_deref().unwrap_or("0"))
            .bind(user_id)
            .bind(user_id)
            .bind(now)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }

        self.find_grant_by_id(context, grant_id).await
    }

    async fn find_listing_by_app_key(
        &self,
        context: &AppstoreRequestContext,
        app_key: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT id FROM appstore_application_listing WHERE tenant_id = ? AND app_key = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(app_key)
            .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(row.map(|(id,)| id))
    }

    async fn find_listing_publisher_id(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT publisher_id FROM appstore_application_listing WHERE tenant_id = ? AND id = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(row.map(|(publisher_id,)| publisher_id))
    }

    async fn find_listing_organization_id(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT organization_id FROM appstore_application_listing WHERE tenant_id = ? AND id = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(row.map(|(organization_id,)| organization_id))
    }

    async fn find_listing_pricing_model(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT pricing_model FROM appstore_application_listing WHERE tenant_id = ? AND id = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(row.map(|(pricing_model,)| pricing_model))
    }

    async fn has_active_entitlement(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        subject_id: &str,
    ) -> Result<bool, AppstoreServiceError> {
        // Expiry stays a caller-side decision so the SQL shape is identical
        // across the SQLite TEXT and Postgres TIMESTAMPTZ dialects.
        let row: Option<(i64,)> = self
            .db
            .query_as::<(i64,)>(
                r#"SELECT 1 FROM appstore_entitlement
                WHERE tenant_id = ? AND listing_id = ? AND subject_type = 'user'
                  AND subject_id = ? AND entitlement_status = 'active'
                LIMIT 1"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id)
            .bind(subject_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(row.is_some())
    }

    async fn find_publisher_member_role(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        user_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"
                SELECT role FROM (
                    SELECT 'owner' AS role
                    FROM appstore_publisher
                    WHERE tenant_id = ? AND organization_id = ? AND id = ? AND owner_user_id = ? AND deleted_at IS NULL
                    UNION ALL
                    SELECT member_role
                    FROM appstore_publisher_member
                    WHERE tenant_id = ? AND organization_id = ? AND publisher_id = ? AND user_id = ? AND member_status = 'active'
                ) publisher_roles
                LIMIT 1
                "#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(publisher_id)
            .bind(user_id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(publisher_id)
            .bind(user_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(row.map(|(role,)| role))
    }
}
