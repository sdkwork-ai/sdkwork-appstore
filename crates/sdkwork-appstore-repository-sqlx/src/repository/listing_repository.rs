use crate::pool::AppstoreSqlxDb;
use chrono::Utc;
use std::collections::HashMap;

use crate::executor::AppstoreTransaction;
use crate::repository::catalog_repository::escape_like;
use crate::repository::operator_action::insert_operator_action_tx;

use crate::db::columns::columns_csv;
use crate::db::columns::APPSTORE_LISTING_COLUMNS;
use crate::db::rows::{
    AdminListingEnrichmentRow, AppDownloadProfileRow, ListingCategoryBindingRow,
    ListingLocalizationRow, ListingMediaRow, ListingRatingRow, ListingRow, ListingSubmissionRow,
    RegionalAvailabilityRow, ReleaseRow,
};
use crate::mapper::row_mapper::{
    map_app_download_profile_row_to_domain, map_category_binding_row_to_domain,
    map_listing_domain_to_row, map_listing_rating_row_to_domain, map_listing_row_to_domain,
    map_localization_domain_to_row, map_localization_row_to_domain, map_media_domain_to_row,
    map_media_row_to_domain, map_regional_row_to_domain, map_submission_domain_to_row,
    map_submission_row_to_domain,
};

use crate::visibility::{
    listing_role_predicate, listing_role_restriction_enabled, viewer_roles_json,
    ListingVisibilityPolicyRow,
};
use sdkwork_appstore_authorization::operator_action::OperatorAction;
use sdkwork_appstore_listing_service::context::AppstoreRequestContext;
use sdkwork_appstore_listing_service::domain::models::{
    AdminListingCategory, AdminListingEnrichment, AdminListingSummary, AppDownloadProfile, Listing,
    ListingCategoryBinding, ListingId, ListingLocalization, ListingMedia, ListingRating,
    ListingSubmission, RegionalAvailability, StoreApp,
};
use sdkwork_appstore_listing_service::error::AppstoreServiceError;
use sdkwork_appstore_listing_service::ports::repository::{AppDistribution, ListingRepositoryPort};
use sdkwork_appstore_listing_service::visibility::ListingVisibilityPolicy;

/// Shared filter predicates of the operator inventory list and its summary.
///
/// The scope predicate leading into these clauses (`tenant_id`,
/// `organization_id`, `deleted_at IS NULL`) is owned by each caller so the
/// summary cannot accidentally widen the list's tenant/organization scope.
fn admin_listing_filter_sql(
    status_filter: Option<&str>,
    review_status_filter: Option<&str>,
    publisher_id: Option<&str>,
    q: Option<&str>,
) -> (String, Option<String>) {
    let mut sql = String::new();
    if status_filter.is_some() {
        sql.push_str(" AND listing_status = ?");
    }
    if review_status_filter.is_some() {
        sql.push_str(" AND review_status = ?");
    }
    if publisher_id.is_some() {
        sql.push_str(" AND publisher_id = ?");
    }
    // Keyword search over the identifiers an operator can see in the table.
    // The pattern is escaped so `%`/`_` cannot widen the match.
    let like_pattern = q.map(|value| format!("%{}%", escape_like(&value.to_lowercase())));
    if like_pattern.is_some() {
        sql.push_str(
            " AND (LOWER(listing_slug) LIKE ? ESCAPE '\\' OR LOWER(listing_no) LIKE ? ESCAPE '\\' OR LOWER(app_key) LIKE ? ESCAPE '\\')",
        );
    }
    (sql, like_pattern)
}

#[derive(Debug, Clone)]
pub struct SqlxListingRepository {
    db: AppstoreSqlxDb,
}

impl SqlxListingRepository {
    pub fn new(db: AppstoreSqlxDb) -> Self {
        Self { db }
    }

    /// Writes one listing row (optimistic `version` guard) inside `transaction`.
    ///
    /// Shared by the plain update and the operator-audited update so both write
    /// exactly the same columns.
    async fn write_listing_row(
        &self,
        transaction: &mut AppstoreTransaction<'_>,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> Result<(), AppstoreServiceError> {
        let (
            _listing_type,
            pricing_model,
            listing_status,
            storefront_visibility,
            review_status,
            content_rating_json,
        ) = map_listing_domain_to_row(listing);

        let result = self
            .db
            .query(
                r#"UPDATE appstore_application_listing SET
                listing_no = ?, app_id = ?, app_key = ?,
                listing_slug = ?, pricing_model = ?, listing_status = ?,
                storefront_visibility = ?, review_status = ?, primary_category_id = ?,
                default_locale = ?, age_rating_code = ?, content_rating_json = ?,
                official_website_url = ?, support_url = ?, privacy_policy_url = ?,
                comments_thread_id = ?, commerce_product_id = ?, current_release_id = ?,
                featured_score = ?, download_count = ?, average_rating = ?,
                rating_count = ?, version = ?, submitted_at = ?, published_at = ?,
                delisted_at = ?, deleted_at = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ? AND version = ?"#,
            )
            .bind(&listing.listing_no)
            .bind(&listing.app_id)
            .bind(&listing.app_key)
            .bind(&listing.listing_slug)
            .bind(&pricing_model)
            .bind(&listing_status)
            .bind(&storefront_visibility)
            .bind(&review_status)
            .bind(&listing.primary_category_id)
            .bind(&listing.default_locale)
            .bind(&listing.age_rating_code)
            .bind(&content_rating_json)
            .bind(&listing.official_website_url)
            .bind(&listing.support_url)
            .bind(&listing.privacy_policy_url)
            .bind(&listing.comments_thread_id)
            .bind(&listing.commerce_product_id)
            .bind(&listing.current_release_id)
            .bind(listing.featured_score)
            .bind(listing.download_count)
            .bind(&listing.average_rating)
            .bind(listing.rating_count)
            .bind(listing.version)
            .bind(listing.submitted_at)
            .bind(listing.published_at)
            .bind(listing.delisted_at)
            .bind(listing.deleted_at)
            .bind(listing.updated_at)
            .bind(listing.id.as_str())
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(listing.version - 1)
            .execute_tx(transaction)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        if result.rows_affected() == 0 {
            return Err(AppstoreServiceError::Conflict(
                "Listing was modified by another request".to_string(),
            ));
        }

        Ok(())
    }

    /// Verified-artifact installer projections for the given releases, keyed
    /// by release id: id, platform, architecture, package format, size.
    async fn find_verified_artifacts_by_releases(
        &self,
        context: &AppstoreRequestContext,
        release_ids: &[&str],
    ) -> Result<std::collections::HashMap<String, Vec<serde_json::Value>>, AppstoreServiceError>
    {
        if release_ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let placeholders = release_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            r#"SELECT release_id, id, platform, architecture, package_format, file_size_bytes
            FROM appstore_application_release_artifact
            WHERE tenant_id = ? AND release_id IN ({placeholders}) AND artifact_status = 'verified'
            ORDER BY id ASC"#
        );
        let mut query = self
            .db
            .query_as::<crate::db::rows::ArtifactSummaryRow>(self.db.adapt_sql(&sql).as_str())
            .bind(&context.tenant_id);
        for release_id in release_ids.iter().copied() {
            query = query.bind(release_id);
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let mut grouped: std::collections::HashMap<String, Vec<serde_json::Value>> =
            std::collections::HashMap::new();
        for row in rows {
            grouped
                .entry(row.release_id.clone())
                .or_default()
                .push(serde_json::json!({
                    "id": row.id,
                    "platform": row.platform,
                    "architecture": row.architecture,
                    "packageFormat": row.package_format,
                    "fileSizeBytes": row.file_size_bytes,
                }));
        }
        Ok(grouped)
    }
}

#[async_trait::async_trait]
impl ListingRepositoryPort for SqlxListingRepository {
    async fn find_listing_by_id(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> Result<Option<Listing>, AppstoreServiceError> {
        let row = self.db.query_as::< ListingRow>(&format!(
            r#"SELECT {} FROM appstore_application_listing WHERE id = ? AND tenant_id = ? AND deleted_at IS NULL"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        ))
        .bind(listing_id.as_str())
        .bind(&context.tenant_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_listing_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_app_distribution(
        &self,
        context: &AppstoreRequestContext,
        app_id: &str,
    ) -> Result<Option<AppDistribution>, AppstoreServiceError> {
        let row: Option<(String, Option<String>)> = self
            .db
            .query_as::<(String, Option<String>)>(
                "SELECT platforms::text, access_url FROM appstore_application \
                 WHERE id = ? AND tenant_id = ? AND organization_id = ? AND deleted_at IS NULL",
            )
            .bind(app_id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(row.map(|(platforms_json, access_url)| {
            let platforms = serde_json::from_str::<Vec<String>>(&platforms_json)
                .unwrap_or_default()
                .into_iter()
                .filter(|code| !code.trim().is_empty())
                .collect();
            AppDistribution {
                platforms,
                access_url,
            }
        }))
    }

    async fn find_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        app_id: &str,
    ) -> Result<Option<AppDownloadProfile>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<AppDownloadProfileRow>(
                r#"SELECT id, tenant_id, organization_id, app_id, mobile_app_qr_url,
                          miniprogram_qr_url, miniprogram_platform_code, updated_by,
                          version, created_at, updated_at
                   FROM appstore_application_download_profile
                   WHERE tenant_id = ? AND organization_id = ? AND app_id = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(app_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        row.map(map_app_download_profile_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn upsert_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        profile: &AppDownloadProfile,
    ) -> Result<(), AppstoreServiceError> {
        let result = self.db
            .query(&self.db.adapt_sql(
                r#"
                INSERT INTO appstore_application_download_profile (
                    id, tenant_id, organization_id, app_id,
                    mobile_app_qr_url, miniprogram_qr_url, miniprogram_platform_code,
                    updated_by, version, created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                ON CONFLICT (tenant_id, app_id) DO UPDATE SET
                    mobile_app_qr_url = EXCLUDED.mobile_app_qr_url,
                    miniprogram_qr_url = EXCLUDED.miniprogram_qr_url,
                    miniprogram_platform_code = EXCLUDED.miniprogram_platform_code,
                    updated_by = EXCLUDED.updated_by,
                    version = EXCLUDED.version,
                    updated_at = EXCLUDED.updated_at
                WHERE appstore_application_download_profile.organization_id = EXCLUDED.organization_id
                "#,
            ))
            .bind(&profile.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&profile.app_id)
            .bind(&profile.mobile_app_qr_url)
            .bind(&profile.miniprogram_qr_url)
            .bind(&profile.miniprogram_platform_code)
            .bind(&profile.updated_by)
            .bind(profile.version)
            .bind(profile.created_at)
            .bind(profile.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        if result.rows_affected() == 0 {
            return Err(AppstoreServiceError::PermissionDenied(
                "application download profile belongs to another organization".to_string(),
            ));
        }
        Ok(())
    }

    async fn publish_release(
        &self,
        context: &AppstoreRequestContext,
        release_id: &str,
    ) -> Result<bool, AppstoreServiceError> {
        let result = self
            .db
            .query(
                r#"UPDATE appstore_application_release
                   SET release_status = ?, published_at = COALESCE(published_at, ?), updated_at = ?
                   WHERE id = ? AND tenant_id = ? AND release_status <> ?"#,
            )
            .bind("published")
            .bind(Utc::now())
            .bind(Utc::now())
            .bind(release_id)
            .bind(&context.tenant_id)
            .bind("retired")
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(result.rows_affected() > 0)
    }

    async fn find_listing_by_slug(
        &self,
        _context: &AppstoreRequestContext,
        tenant_id: &str,
        listing_slug: &str,
    ) -> Result<Option<Listing>, AppstoreServiceError> {
        let row = self.db.query_as::< ListingRow>(&format!(
            r#"SELECT {} FROM appstore_application_listing WHERE tenant_id = ? AND listing_slug = ? AND deleted_at IS NULL"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        ))
        .bind(tenant_id)
        .bind(listing_slug)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_listing_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_listing_by_app_id(
        &self,
        context: &AppstoreRequestContext,
        app_id: &str,
    ) -> Result<Option<Listing>, AppstoreServiceError> {
        let row = self.db.query_as::< ListingRow>(&format!(
          r#"SELECT {} FROM appstore_application_listing WHERE tenant_id = ? AND organization_id = ? AND app_id = ? AND deleted_at IS NULL"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        ))
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(app_id)
        .fetch_optional(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_listing_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_listings_by_publisher(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Listing>, AppstoreServiceError> {
        let rows = if let Some(cursor_id) = cursor {
            self.db
                .query_as::<ListingRow>(&format!(
                    r#"SELECT {} FROM appstore_application_listing
                WHERE tenant_id = ? AND organization_id = ? AND publisher_id = ? AND deleted_at IS NULL AND id > ?
                ORDER BY id ASC LIMIT ?"#,
                    columns_csv(APPSTORE_LISTING_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(publisher_id)
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            self.db
                .query_as::<ListingRow>(&format!(
                    r#"SELECT {} FROM appstore_application_listing
                WHERE tenant_id = ? AND organization_id = ? AND publisher_id = ? AND deleted_at IS NULL
                ORDER BY id ASC LIMIT ?"#,
                    columns_csv(APPSTORE_LISTING_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(publisher_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        rows.into_iter()
            .map(map_listing_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_listing(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> Result<(), AppstoreServiceError> {
        let (
            listing_type,
            pricing_model,
            listing_status,
            storefront_visibility,
            review_status,
            content_rating_json,
        ) = map_listing_domain_to_row(listing);

        self.db.query(
            r#"INSERT INTO appstore_application_listing (
                id, tenant_id, organization_id, app_id, publisher_id, listing_no,
                app_key, listing_slug, listing_type, pricing_model,
                listing_status, storefront_visibility, review_status, primary_category_id,
                default_locale, age_rating_code, content_rating_json, official_website_url,
                support_url, privacy_policy_url, comments_thread_id, commerce_product_id,
                current_release_id, featured_score, download_count, average_rating,
                rating_count, version, submitted_at, published_at, delisted_at, deleted_at,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(listing.id.as_str())
        .bind(&context.tenant_id)
        .bind(&context.organization_id)
        .bind(&listing.app_id)
        .bind(&listing.publisher_id)
        .bind(&listing.listing_no)
        .bind(&listing.app_key)
        .bind(&listing.listing_slug)
        .bind(&listing_type)
        .bind(&pricing_model)
        .bind(&listing_status)
        .bind(&storefront_visibility)
        .bind(&review_status)
        .bind(&listing.primary_category_id)
        .bind(&listing.default_locale)
        .bind(&listing.age_rating_code)
        .bind(&content_rating_json)
        .bind(&listing.official_website_url)
        .bind(&listing.support_url)
        .bind(&listing.privacy_policy_url)
        .bind(&listing.comments_thread_id)
        .bind(&listing.commerce_product_id)
        .bind(&listing.current_release_id)
        .bind(listing.featured_score)
        .bind(listing.download_count)
        .bind(&listing.average_rating)
        .bind(listing.rating_count)
        .bind(listing.version)
        .bind(listing.submitted_at)
        .bind(listing.published_at)
        .bind(listing.delisted_at)
        .bind(listing.deleted_at)
        .bind(listing.created_at)
        .bind(listing.updated_at)
        .execute_unified(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_listing(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> Result<(), AppstoreServiceError> {
        let mut transaction = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        self.write_listing_row(&mut transaction, context, listing)
            .await?;
        transaction
            .commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(())
    }

    async fn update_listing_with_operator_action(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
        action: &OperatorAction,
    ) -> Result<(), AppstoreServiceError> {
        let mut transaction = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        self.write_listing_row(&mut transaction, context, listing)
            .await?;
        insert_operator_action_tx(
            &self.db,
            &mut transaction,
            &context.tenant_id,
            &context.organization_id,
            action,
        )
        .await
        .map_err(AppstoreServiceError::Internal)?;
        transaction
            .commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(())
    }
    async fn find_localization(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        locale: &str,
    ) -> Result<Option<ListingLocalization>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ListingLocalizationRow>(
                r#"SELECT id, tenant_id, organization_id, listing_id, locale, display_name,
                subtitle, short_description, full_description, whats_new_summary,
                keywords_json, created_at, updated_at
            FROM appstore_application_listing_localization
            WHERE tenant_id = ? AND listing_id = ? AND locale = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .bind(locale)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_localization_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn upsert_localization(
        &self,
        context: &AppstoreRequestContext,
        localization: &ListingLocalization,
    ) -> Result<(), AppstoreServiceError> {
        let keywords_json = map_localization_domain_to_row(localization);

        self.db
            .query(
                r#"INSERT INTO appstore_application_listing_localization (
                id, tenant_id, organization_id, listing_id, locale, display_name,
                subtitle, short_description, full_description, whats_new_summary,
                keywords_json, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (tenant_id, listing_id, locale) DO UPDATE SET
                display_name = excluded.display_name,
                subtitle = excluded.subtitle,
                short_description = excluded.short_description,
                full_description = excluded.full_description,
                whats_new_summary = excluded.whats_new_summary,
                keywords_json = excluded.keywords_json,
                updated_at = excluded.updated_at"#,
            )
            .bind(&localization.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(localization.listing_id.as_str())
            .bind(&localization.locale)
            .bind(&localization.display_name)
            .bind(&localization.subtitle)
            .bind(&localization.short_description)
            .bind(&localization.full_description)
            .bind(&localization.whats_new_summary)
            .bind(&keywords_json)
            .bind(localization.created_at)
            .bind(localization.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_media_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> Result<Vec<ListingMedia>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<ListingMediaRow>(
                r#"SELECT id, tenant_id, organization_id, listing_id, media_role, media_resource_id,
                drive_node_id, platform_scope, sort_order, locale, created_at, updated_at
            FROM appstore_application_listing_media
            WHERE tenant_id = ? AND listing_id = ?
            ORDER BY sort_order ASC"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_media_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_media_by_id(
        &self,
        context: &AppstoreRequestContext,
        media_id: &str,
    ) -> Result<Option<ListingMedia>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ListingMediaRow>(
                r#"SELECT id, tenant_id, organization_id, listing_id, media_role, media_resource_id,
                drive_node_id, platform_scope, sort_order, locale, created_at, updated_at
            FROM appstore_application_listing_media
            WHERE tenant_id = ? AND id = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(media_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_media_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_media(
        &self,
        context: &AppstoreRequestContext,
        media: &ListingMedia,
    ) -> Result<(), AppstoreServiceError> {
        let media_role = map_media_domain_to_row(media);

        self.db
            .query(
                r#"INSERT INTO appstore_application_listing_media (
                id, tenant_id, organization_id, listing_id, media_role, media_resource_id,
                drive_node_id, platform_scope, sort_order, locale, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(&media.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(media.listing_id.as_str())
            .bind(&media_role)
            .bind(&media.media_resource_id)
            .bind(&media.drive_node_id)
            .bind(&media.platform_scope)
            .bind(media.sort_order)
            .bind(&media.locale)
            .bind(media.created_at)
            .bind(media.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn delete_media(
        &self,
        context: &AppstoreRequestContext,
        media_id: &str,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(r#"DELETE FROM appstore_application_listing_media WHERE tenant_id = ? AND organization_id = ? AND id = ?"#)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(media_id)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_category_bindings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> Result<Vec<ListingCategoryBinding>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<ListingCategoryBindingRow>(
                r#"SELECT id, tenant_id, listing_id, category_id, is_primary, created_at
            FROM appstore_application_listing_category_binding
            WHERE tenant_id = ? AND listing_id = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_category_binding_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn replace_category_bindings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        bindings: &[ListingCategoryBinding],
    ) -> Result<(), AppstoreServiceError> {
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        self.db.query(
            r#"DELETE FROM appstore_application_listing_category_binding WHERE tenant_id = ? AND listing_id = ?"#,
        )
        .bind(&context.tenant_id)
        .bind(listing_id.as_str())
        .execute_tx(&mut tx)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        for binding in bindings {
            self.db
                .query(
                    r#"INSERT INTO appstore_application_listing_category_binding
                (id, tenant_id, listing_id, category_id, is_primary, created_at)
                VALUES (?, ?, ?, ?, ?, ?)"#,
                )
                .bind(&binding.id)
                .bind(&context.tenant_id)
                .bind(binding.listing_id.as_str())
                .bind(&binding.category_id)
                .bind(if binding.is_primary { 1 } else { 0 })
                .bind(binding.created_at)
                .execute_tx(&mut tx)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        }

        tx.commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_regional_availability(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> Result<Vec<RegionalAvailability>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<RegionalAvailabilityRow>(
                r#"SELECT id, tenant_id, organization_id, listing_id, region_code,
                availability_status, effective_at, expires_at, created_at, updated_at
            FROM appstore_regional_availability
            WHERE tenant_id = ? AND listing_id = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_regional_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn replace_regional_availability(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        availabilities: &[RegionalAvailability],
    ) -> Result<(), AppstoreServiceError> {
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        self.db.query(
            r#"DELETE FROM appstore_regional_availability WHERE tenant_id = ? AND organization_id = ? AND listing_id = ?"#,
        )
        .bind(&context.tenant_id)
        .bind(&context.organization_id)
        .bind(listing_id.as_str())
        .execute_tx(&mut tx)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        for avail in availabilities {
            self.db
                .query(
                    r#"INSERT INTO appstore_regional_availability
                (id, tenant_id, organization_id, listing_id, region_code,
                 availability_status, effective_at, expires_at, created_at, updated_at)
                VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                )
                .bind(&avail.id)
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(avail.listing_id.as_str())
                .bind(&avail.region_code)
                .bind(&avail.availability_status)
                .bind(avail.effective_at)
                .bind(avail.expires_at)
                .bind(avail.created_at)
                .bind(avail.updated_at)
                .execute_tx(&mut tx)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        }

        tx.commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_releases_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        cursor: Option<&str>,
        limit: i32,
        published_only: bool,
    ) -> Result<Vec<serde_json::Value>, AppstoreServiceError> {
        let release_cols = r#"id, tenant_id, organization_id, listing_id, release_no, channel_id,
            version_name, version_code, build_number, release_status, minimum_os_version,
            release_notes_default_locale, manifest_snapshot_json, submitted_at, approved_at,
            published_at, retired_at, version, created_at, updated_at"#;
        // Public reads only ever see published releases; draft/approved/retired
        // management states stay in the publisher view.
        let status_filter = if published_only {
            " AND release_status = 'published'"
        } else {
            ""
        };

        let rows = if let Some(cursor_id) = cursor {
            self.db
                .query_as::<ReleaseRow>(&format!(
                    r#"SELECT {} FROM appstore_application_release
                WHERE tenant_id = ? AND listing_id = ? AND id > ?{}"#,
                    release_cols, status_filter
                ))
                .bind(&context.tenant_id)
                .bind(listing_id.as_str())
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            self.db
                .query_as::<ReleaseRow>(&format!(
                    r#"SELECT {} FROM appstore_application_release
                WHERE tenant_id = ? AND listing_id = ?{}"#,
                    release_cols, status_filter
                ))
                .bind(&context.tenant_id)
                .bind(listing_id.as_str())
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        let values: Vec<serde_json::Value> = rows
            .into_iter()
            .map(|r| {
                serde_json::json!({
                    "id": r.id,
                    "tenant_id": r.tenant_id,
                    "organization_id": r.organization_id,
                    "listing_id": r.listing_id,
                    "release_no": r.release_no,
                    "channel_id": r.channel_id,
                    "version_name": r.version_name,
                    "version_code": r.version_code,
                    "build_number": r.build_number,
                    "release_status": r.release_status,
                    "minimum_os_version": r.minimum_os_version,
                    "release_notes_default_locale": r.release_notes_default_locale,
                    "manifest_snapshot_json": r.manifest_snapshot_json,
                    "submitted_at": r.submitted_at,
                    "approved_at": r.approved_at,
                    "published_at": r.published_at,
                    "retired_at": r.retired_at,
                    "version": r.version,
                    "created_at": r.created_at,
                    "updated_at": r.updated_at,
                })
            })
            .collect();

        Ok(values)
    }

    async fn insert_submission(
        &self,
        context: &AppstoreRequestContext,
        submission: &ListingSubmission,
    ) -> Result<(), AppstoreServiceError> {
        let (submission_type, submission_status, payload_snapshot_json) =
            map_submission_domain_to_row(submission);

        self.db
            .query(
                r#"INSERT INTO appstore_application_listing_submission (
                id, tenant_id, organization_id, listing_id, release_id, submission_no,
                submission_type, submission_status, submitted_by, submitted_at,
                payload_snapshot_json, idempotency_key, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(&submission.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(submission.listing_id.as_str())
            .bind(&submission.release_id)
            .bind(&submission.submission_no)
            .bind(&submission_type)
            .bind(&submission_status)
            .bind(&submission.submitted_by)
            .bind(submission.submitted_at)
            .bind(&payload_snapshot_json)
            .bind(&submission.idempotency_key)
            .bind(submission.created_at)
            .bind(submission.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_submission_by_id(
        &self,
        context: &AppstoreRequestContext,
        submission_id: &str,
    ) -> Result<Option<ListingSubmission>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ListingSubmissionRow>(
                r#"SELECT id, tenant_id, organization_id, listing_id, release_id, submission_no,
                submission_type, submission_status, submitted_by, submitted_at,
                payload_snapshot_json, idempotency_key, created_at, updated_at
            FROM appstore_application_listing_submission
            WHERE tenant_id = ? AND id = ?"#,
            )
            .bind(&context.tenant_id)
            .bind(submission_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_submission_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn update_submission(
        &self,
        context: &AppstoreRequestContext,
        submission: &ListingSubmission,
    ) -> Result<(), AppstoreServiceError> {
        let (submission_type, submission_status, payload_snapshot_json) =
            map_submission_domain_to_row(submission);

        self.db
            .query(
                r#"UPDATE appstore_application_listing_submission
            SET release_id = ?, submission_type = ?, submission_status = ?, submitted_by = ?,
                submitted_at = ?, payload_snapshot_json = ?, idempotency_key = ?, updated_at = ?
            WHERE tenant_id = ? AND organization_id = ? AND id = ?"#,
            )
            .bind(&submission.release_id)
            .bind(&submission_type)
            .bind(&submission_status)
            .bind(&submission.submitted_by)
            .bind(submission.submitted_at)
            .bind(&payload_snapshot_json)
            .bind(&submission.idempotency_key)
            .bind(submission.updated_at)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&submission.id)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_submissions_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> Result<Vec<ListingSubmission>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<ListingSubmissionRow>(
                r#"SELECT id, tenant_id, organization_id, listing_id, release_id, submission_no,
                submission_type, submission_status, submitted_by, submitted_at,
                payload_snapshot_json, idempotency_key, created_at, updated_at
            FROM appstore_application_listing_submission
            WHERE tenant_id = ? AND listing_id = ?
            ORDER BY created_at DESC"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_submission_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn admin_list_listings(
        &self,
        context: &AppstoreRequestContext,
        status_filter: Option<&str>,
        review_status_filter: Option<&str>,
        publisher_id: Option<&str>,
        q: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Listing>, AppstoreServiceError> {
        let mut sql = format!(
            r#"SELECT {} FROM appstore_application_listing WHERE tenant_id = ? AND organization_id = ? AND deleted_at IS NULL"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        );

        let (filter_sql, like_pattern) =
            admin_listing_filter_sql(status_filter, review_status_filter, publisher_id, q);
        sql.push_str(&filter_sql);
        if cursor.is_some() {
            // Newest first with the id as the tie-breaker: a keyset cursor
            // resolves the cursor row's own ordering tuple in SQL so paging
            // stays stable when rows are inserted between requests.
            sql.push_str(
                " AND (created_at < (SELECT c.created_at FROM appstore_application_listing c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) OR (created_at = (SELECT c.created_at FROM appstore_application_listing c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) AND id < ?))",
            );
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");

        let mut query = self.db.query_as::<ListingRow>(&sql);
        query = query
            .bind(&context.tenant_id)
            .bind(&context.organization_id);
        if let Some(s) = status_filter {
            query = query.bind(s);
        }
        if let Some(s) = review_status_filter {
            query = query.bind(s);
        }
        if let Some(s) = publisher_id {
            query = query.bind(s);
        }
        if let Some(pattern) = &like_pattern {
            query = query.bind(pattern).bind(pattern).bind(pattern);
        }
        if let Some(c) = cursor {
            query = query
                .bind(c)
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(c)
                .bind(&context.tenant_id)
                .bind(&context.organization_id)
                .bind(c);
        }
        query = query.bind(limit);

        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_listing_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn list_public_listings(
        &self,
        context: &AppstoreRequestContext,
        q: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Listing>, AppstoreServiceError> {
        let mut sql = format!(
            r#"SELECT {} FROM appstore_application_listing
               WHERE tenant_id = ? AND organization_id = '0'
                 AND deleted_at IS NULL
                 AND listing_status IN ('active', 'published')"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        );
        let like_pattern = q.map(|value| format!("%{}%", escape_like(&value.to_lowercase())));
        if like_pattern.is_some() {
            sql.push_str(
                " AND (LOWER(listing_slug) LIKE ? ESCAPE '\\' OR LOWER(listing_no) LIKE ? ESCAPE '\\' OR LOWER(app_key) LIKE ? ESCAPE '\\')",
            );
        }
        if cursor.is_some() {
            sql.push_str(
                " AND (created_at < (SELECT c.created_at FROM appstore_application_listing c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = '0') OR (created_at = (SELECT c.created_at FROM appstore_application_listing c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = '0') AND id < ?))",
            );
        }
        sql.push_str(" ORDER BY created_at DESC, id DESC LIMIT ?");

        let mut query = self.db.query_as::<ListingRow>(&self.db.adapt_sql(&sql));
        query = query.bind(&context.tenant_id);
        if let Some(pattern) = &like_pattern {
            query = query.bind(pattern).bind(pattern).bind(pattern);
        }
        if let Some(cursor_id) = cursor {
            query = query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id);
        }
        query = query.bind(limit);
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        rows.into_iter()
            .map(map_listing_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn import_public_listing(
        &self,
        context: &AppstoreRequestContext,
        public_listing_id: &str,
    ) -> Result<Listing, AppstoreServiceError> {
        if public_listing_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "listingId is required".to_string(),
            ));
        }
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        let cloned = crate::repository::public_market::clone_public_listing_for_org(
            &self.db,
            &mut tx,
            &context.tenant_id,
            &context.organization_id,
            public_listing_id.trim(),
        )
        .await
        .map_err(crate::repository::public_market::map_to_listing_error);
        let new_listing_id = match cloned {
            Ok(listing_id) => listing_id,
            Err(error) => {
                let _ = tx.rollback().await;
                return Err(error);
            }
        };
        let sql = format!(
            "SELECT {} FROM appstore_application_listing \
             WHERE id = ? AND tenant_id = ? AND organization_id = ? AND deleted_at IS NULL",
            columns_csv(APPSTORE_LISTING_COLUMNS)
        );
        let row = self
            .db
            .query_as::<ListingRow>(&self.db.adapt_sql(&sql))
            .bind(&new_listing_id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .fetch_optional_tx(&mut tx)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")));
        match row {
            Ok(Some(row)) => {
                tx.commit()
                    .await
                    .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
                map_listing_row_to_domain(row).map_err(AppstoreServiceError::Internal)
            }
            Ok(None) => {
                let _ = tx.rollback().await;
                Err(AppstoreServiceError::Internal(
                    "Imported listing row was not persisted".to_string(),
                ))
            }
            Err(error) => {
                let _ = tx.rollback().await;
                Err(error)
            }
        }
    }

    async fn admin_listing_summary(
        &self,
        context: &AppstoreRequestContext,
        status_filter: Option<&str>,
        review_status_filter: Option<&str>,
        publisher_id: Option<&str>,
        q: Option<&str>,
    ) -> Result<AdminListingSummary, AppstoreServiceError> {
        let (filter_sql, like_pattern) =
            admin_listing_filter_sql(status_filter, review_status_filter, publisher_id, q);
        let sql = format!(
            r#"SELECT COUNT(*),
                      COALESCE(SUM(CASE WHEN listing_status = 'active' THEN 1 ELSE 0 END), 0),
                      COALESCE(SUM(CASE WHEN review_status = 'in_review' THEN 1 ELSE 0 END), 0),
                      COALESCE(SUM(CASE WHEN storefront_visibility = 'featured' THEN 1 ELSE 0 END), 0)
               FROM appstore_application_listing
               WHERE tenant_id = ? AND organization_id = ? AND deleted_at IS NULL{filter_sql}"#
        );
        let mut query = self.db.query_as::<(i64, i64, i64, i64)>(&sql);
        query = query
            .bind(&context.tenant_id)
            .bind(&context.organization_id);
        if let Some(status) = status_filter {
            query = query.bind(status);
        }
        if let Some(review_status) = review_status_filter {
            query = query.bind(review_status);
        }
        if let Some(publisher) = publisher_id {
            query = query.bind(publisher);
        }
        if let Some(pattern) = &like_pattern {
            query = query.bind(pattern).bind(pattern).bind(pattern);
        }
        let (total, published, in_review, featured) = query
            .fetch_one(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(AdminListingSummary {
            total,
            published,
            in_review,
            featured,
        })
    }

    async fn admin_listing_enrichments(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: &[String],
    ) -> Result<Vec<AdminListingEnrichment>, AppstoreServiceError> {
        if listing_ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders = listing_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        // Display name, icon, and category names are owned by separate tables.
        // One bounded query over the page's ids keeps the operator list a single
        // read instead of one request per row from the browser.
        let sql = format!(
            r#"
            SELECT l.id AS listing_id,
                   COALESCE(ll.display_name, a.display_name, l.app_key) AS display_name,
                   COALESCE(
                       (SELECT m.media_resource_id
                        FROM appstore_application_listing_media m
                        WHERE m.listing_id = l.id AND m.tenant_id = l.tenant_id
                          AND LOWER(m.media_role) = 'icon'
                        ORDER BY m.sort_order ASC, m.id ASC
                        LIMIT 1),
                       a.icon_media_id
                   ) AS icon_media_resource_id,
                   c.id AS category_id,
                   c.category_code AS category_code,
                   COALESCE(cl.display_name, c.category_code) AS category_display_name,
                   b.is_primary AS category_is_primary
            FROM appstore_application_listing l
            LEFT JOIN appstore_application_listing_localization ll
                ON ll.listing_id = l.id
               AND ll.tenant_id = l.tenant_id
               AND ll.locale = l.default_locale
            LEFT JOIN appstore_application a
                ON a.id = l.app_id AND a.tenant_id = l.tenant_id
            LEFT JOIN appstore_application_listing_category_binding b
                ON b.listing_id = l.id AND b.tenant_id = l.tenant_id
            LEFT JOIN appstore_category c
                ON c.id = b.category_id AND c.tenant_id = b.tenant_id
               AND c.organization_id = l.organization_id
            LEFT JOIN appstore_category_localization cl
                ON cl.category_id = c.id
               AND cl.tenant_id = c.tenant_id
               AND cl.organization_id = c.organization_id
               AND cl.locale = l.default_locale
            WHERE l.tenant_id = ? AND l.id IN ({placeholders})
            ORDER BY l.id ASC, b.is_primary DESC, c.sort_order ASC, c.id ASC
            "#,
        );

        let mut query = self
            .db
            .query_as::<AdminListingEnrichmentRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id);
        for listing_id in listing_ids {
            query = query.bind(listing_id);
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        let mut order: Vec<String> = Vec::new();
        let mut by_listing: HashMap<String, AdminListingEnrichment> = HashMap::new();
        for row in rows {
            if !by_listing.contains_key(&row.listing_id) {
                order.push(row.listing_id.clone());
                by_listing.insert(
                    row.listing_id.clone(),
                    AdminListingEnrichment {
                        listing_id: row.listing_id.clone(),
                        display_name: row.display_name,
                        icon_media_resource_id: row.icon_media_resource_id,
                        categories: Vec::new(),
                    },
                );
            }

            // The left joins yield one row per category binding; a listing with
            // no binding (or a binding whose category row is missing) keeps an
            // empty category list rather than a synthetic one.
            if let (Some(category_id), Some(category_code), Some(display_name)) = (
                row.category_id,
                row.category_code,
                row.category_display_name,
            ) {
                if let Some(entry) = by_listing.get_mut(&row.listing_id) {
                    entry.categories.push(AdminListingCategory {
                        category_id,
                        category_code,
                        display_name,
                        is_primary: row.category_is_primary.unwrap_or(0) != 0,
                    });
                }
            }
        }

        Ok(order
            .into_iter()
            .filter_map(|listing_id| by_listing.remove(&listing_id))
            .collect())
    }

    async fn find_app_by_key(
        &self,
        context: &AppstoreRequestContext,
        app_key: &str,
    ) -> Result<Option<StoreApp>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<(
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                String,
                Option<String>,
                String,
                String,
            )>(
                r#"SELECT id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug,
                display_name, default_locale, app_type, app_status, distribution_status,
                review_status, current_listing_id, created_at, updated_at
            FROM appstore_application
            WHERE tenant_id = ? AND organization_id = ? AND app_key = ? AND deleted_at IS NULL
            LIMIT 1"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(app_key)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(row.map(
            |(
                id,
                tenant_id,
                organization_id,
                publisher_id,
                app_no,
                app_key,
                app_slug,
                display_name,
                default_locale,
                app_type,
                app_status,
                distribution_status,
                review_status,
                current_listing_id,
                created_at,
                updated_at,
            )| {
                StoreApp {
                    id,
                    tenant_id,
                    organization_id,
                    publisher_id,
                    app_no,
                    app_key,
                    app_slug,
                    display_name,
                    default_locale,
                    app_type,
                    app_status,
                    distribution_status,
                    review_status,
                    current_listing_id,
                    created_at: created_at.parse().unwrap_or_else(|_| Utc::now()),
                    updated_at: updated_at.parse().unwrap_or_else(|_| Utc::now()),
                }
            },
        ))
    }

    async fn bootstrap_app_and_listing(
        &self,
        context: &AppstoreRequestContext,
        app: &StoreApp,
        listing: &Listing,
    ) -> Result<(), AppstoreServiceError> {
        let (
            listing_type,
            pricing_model,
            listing_status,
            storefront_visibility,
            review_status,
            content_rating_json,
        ) = map_listing_domain_to_row(listing);

        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        self.db
            .query(
                r#"INSERT INTO appstore_application (
                id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug,
                display_name, default_locale, app_type, runtime_family, runtime_framework,
                app_status, distribution_status, review_status, monetization_mode,
                content_rating_json, icon, icon_resource_snapshot, resource_list, config,
                runtime_status, install_skill, install_config, install_platforms, platforms,
                release_notes, artifact_resource_snapshot, rating_avg, manifest_snapshot_json,
                version, current_listing_id, owner_user_id, created_at, updated_at
            ) VALUES (
                ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'WEB', 'REACT', ?, ?, ?, 'free',
                '{}', '{}', '', '[]', '{}', 1, '{}', '{}', '[]', '[]', '[]', '', '0', '{}',
                1, ?, ?, ?, ?
            )"#,
            )
            .bind(&app.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&app.publisher_id)
            .bind(&app.app_no)
            .bind(&app.app_key)
            .bind(&app.app_slug)
            .bind(&app.display_name)
            .bind(&app.default_locale)
            .bind(&app.app_type)
            .bind(&app.app_status)
            .bind(&app.distribution_status)
            .bind(&app.review_status)
            .bind(listing.id.as_str())
            .bind(if context.user_id.trim().is_empty() {
                None::<String>
            } else {
                Some(context.user_id.clone())
            })
            .bind(app.created_at)
            .bind(app.updated_at)
            .execute_tx(&mut tx)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        self.db.query(
            r#"INSERT INTO appstore_application_listing (
                id, tenant_id, organization_id, app_id, publisher_id, listing_no,
                app_key, listing_slug, listing_type, pricing_model,
                listing_status, storefront_visibility, review_status, primary_category_id,
                default_locale, age_rating_code, content_rating_json, official_website_url,
                support_url, privacy_policy_url, comments_thread_id, commerce_product_id,
                current_release_id, featured_score, download_count, average_rating,
                rating_count, version, submitted_at, published_at, delisted_at, deleted_at,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(listing.id.as_str())
        .bind(&context.tenant_id)
        .bind(&context.organization_id)
        .bind(&listing.app_id)
        .bind(&listing.publisher_id)
        .bind(&listing.listing_no)
        .bind(&listing.app_key)
        .bind(&listing.listing_slug)
        .bind(&listing_type)
        .bind(&pricing_model)
        .bind(&listing_status)
        .bind(&storefront_visibility)
        .bind(&review_status)
        .bind(&listing.primary_category_id)
        .bind(&listing.default_locale)
        .bind(&listing.age_rating_code)
        .bind(&content_rating_json)
        .bind(&listing.official_website_url)
        .bind(&listing.support_url)
        .bind(&listing.privacy_policy_url)
        .bind(&listing.comments_thread_id)
        .bind(&listing.commerce_product_id)
        .bind(&listing.current_release_id)
        .bind(listing.featured_score)
        .bind(listing.download_count)
        .bind(&listing.average_rating)
        .bind(listing.rating_count)
        .bind(listing.version)
        .bind(listing.submitted_at)
        .bind(listing.published_at)
        .bind(listing.delisted_at)
        .bind(listing.deleted_at)
        .bind(listing.created_at)
        .bind(listing.updated_at)
        .execute_tx(&mut tx)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        tx.commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(())
    }

    async fn find_release_history_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<serde_json::Value>, AppstoreServiceError> {
        let release_cols = r#"id, tenant_id, organization_id, listing_id, release_no, channel_id,
            version_name, version_code, build_number, release_status, minimum_os_version,
            release_notes_default_locale, manifest_snapshot_json, submitted_at, approved_at,
            published_at, retired_at, version, created_at, updated_at"#;

        let rows = if let Some(cursor_id) = cursor {
            self.db.query_as::< ReleaseRow>(&format!(
                r#"SELECT {release_cols} FROM appstore_application_release r
                WHERE r.tenant_id = ? AND r.listing_id = ?
                  AND (
                    CAST(r.version_code AS INTEGER) < (
                        SELECT CAST(version_code AS INTEGER) FROM appstore_application_release WHERE id = ? AND tenant_id = ?
                    )
                    OR (
                        CAST(r.version_code AS INTEGER) = (
                            SELECT CAST(version_code AS INTEGER) FROM appstore_application_release WHERE id = ? AND tenant_id = ?
                        )
                        AND r.id < ?
                    )
                  )
                ORDER BY CAST(r.version_code AS INTEGER) DESC, r.id DESC
                LIMIT ?"#
            ))
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .bind(cursor_id)
            .bind(&context.tenant_id)
            .bind(cursor_id)
            .bind(&context.tenant_id)
            .bind(cursor_id)
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?
        } else {
            self.db
                .query_as::<ReleaseRow>(&format!(
                    r#"SELECT {release_cols} FROM appstore_application_release
                WHERE tenant_id = ? AND listing_id = ?
                ORDER BY CAST(version_code AS INTEGER) DESC, id DESC
                LIMIT ?"#
                ))
                .bind(&context.tenant_id)
                .bind(listing_id.as_str())
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?
        };

        // Storefront install flows resolve the platform installer from this
        // projection: verified artifacts only, grouped per release, in
        // deterministic id order.
        let release_ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
        let id_refs: Vec<&str> = release_ids.iter().map(|id| id.as_str()).collect();
        let artifacts_by_release = self
            .find_verified_artifacts_by_releases(context, &id_refs)
            .await?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let mut release = serde_json::json!({
                    "id": r.id,
                    "tenant_id": r.tenant_id,
                    "organization_id": r.organization_id,
                    "listing_id": r.listing_id,
                    "release_no": r.release_no,
                    "channel_id": r.channel_id,
                    "version_name": r.version_name,
                    "version_code": r.version_code,
                    "build_number": r.build_number,
                    "release_status": r.release_status,
                    "minimum_os_version": r.minimum_os_version,
                    "release_notes_default_locale": r.release_notes_default_locale,
                    "manifest_snapshot_json": r.manifest_snapshot_json,
                    "submitted_at": r.submitted_at,
                    "approved_at": r.approved_at,
                    "published_at": r.published_at,
                    "retired_at": r.retired_at,
                    "version": r.version,
                    "created_at": r.created_at,
                    "updated_at": r.updated_at,
                });
                if let Some(artifacts) = artifacts_by_release.get(&r.id) {
                    release["artifacts"] = serde_json::json!(artifacts);
                }
                release
            })
            .collect())
    }

    async fn find_similar_listings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        primary_category_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Listing>, AppstoreServiceError> {
        let role_restricted = listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)?;
        let mut visible_filter = String::from(
            "listing_status = 'active' AND storefront_visibility IN ('visible', 'featured') AND deleted_at IS NULL",
        );
        if role_restricted {
            visible_filter.push_str(" AND ");
            visible_filter.push_str(&listing_role_predicate(&self.db, "l"));
        }
        let mut sql = format!(
            r#"SELECT {} FROM appstore_application_listing l
                WHERE tenant_id = ? AND primary_category_id = ? AND id != ?
                  AND {visible_filter}"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        );
        if cursor.is_some() {
            sql.push_str(" AND l.id > ?");
        }
        sql.push_str(" ORDER BY id ASC LIMIT ?");
        let mut query = self
            .db
            .query_as::<ListingRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(primary_category_id)
            .bind(listing_id.as_str());
        if role_restricted {
            query = query.bind(viewer_roles_json(&context.role_codes));
        }
        if let Some(cursor_id) = cursor {
            query = query.bind(cursor_id);
        }
        query = query.bind(limit);
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        rows.into_iter()
            .map(map_listing_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_developer_other_listings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        publisher_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Listing>, AppstoreServiceError> {
        let role_restricted = listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)?;
        let mut visible_filter = String::from(
            "listing_status = 'active' AND storefront_visibility IN ('visible', 'featured') AND deleted_at IS NULL",
        );
        if role_restricted {
            visible_filter.push_str(" AND ");
            visible_filter.push_str(&listing_role_predicate(&self.db, "l"));
        }
        let mut sql = format!(
            r#"SELECT {} FROM appstore_application_listing l
                WHERE tenant_id = ? AND publisher_id = ? AND id != ?
                  AND {visible_filter}"#,
            columns_csv(APPSTORE_LISTING_COLUMNS)
        );
        if cursor.is_some() {
            sql.push_str(" AND l.id > ?");
        }
        sql.push_str(" ORDER BY id ASC LIMIT ?");
        let mut query = self
            .db
            .query_as::<ListingRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(publisher_id)
            .bind(listing_id.as_str());
        if role_restricted {
            query = query.bind(viewer_roles_json(&context.role_codes));
        }
        if let Some(cursor_id) = cursor {
            query = query.bind(cursor_id);
        }
        query = query.bind(limit);
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        rows.into_iter()
            .map(map_listing_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_listing_editorial(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        default_locale: &str,
    ) -> Result<(Option<String>, Option<String>), AppstoreServiceError> {
        let highlight_row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT ci.highlight_json FROM appstore_catalog_collection_item ci
               INNER JOIN appstore_catalog_collection c
                 ON c.id = ci.collection_id AND c.tenant_id = ci.tenant_id
               WHERE ci.tenant_id = ? AND ci.listing_id = ?
                 AND c.collection_type = 'editorial'
               ORDER BY ci.sort_order ASC
               LIMIT 1"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let editorial_highlight = highlight_row.and_then(|(highlight_json,)| {
            serde_json::from_str::<serde_json::Value>(&highlight_json)
                .ok()
                .and_then(|value| {
                    value
                        .get("editorial_highlight")
                        .or_else(|| value.get("editorialHighlight"))
                        .and_then(|v| v.as_str())
                        .map(str::to_owned)
                })
        });

        let note_row: Option<(Option<String>,)> = self
            .db
            .query_as::<(Option<String>,)>(
                r#"SELECT cl.description FROM appstore_catalog_collection_item ci
               INNER JOIN appstore_catalog_collection c
                 ON c.id = ci.collection_id AND c.tenant_id = ci.tenant_id
               LEFT JOIN appstore_catalog_collection_localization cl
                 ON cl.collection_id = ci.collection_id
                AND cl.tenant_id = ci.tenant_id
                AND cl.locale = ?
               WHERE ci.tenant_id = ? AND ci.listing_id = ?
                 AND c.collection_type = 'editorial'
               ORDER BY ci.sort_order ASC
               LIMIT 1"#,
            )
            .bind(default_locale)
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let collection_editorial_note = note_row.and_then(|(description,)| description);

        Ok((editorial_highlight, collection_editorial_note))
    }

    async fn find_ratings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<ListingRating>, AppstoreServiceError> {
        let mut sql = String::from(
            r#"
            SELECT id, tenant_id, organization_id, listing_id, user_id, rating, title,
                   created_at, updated_at
            FROM appstore_application_listing_rating
            WHERE tenant_id = ? AND listing_id = ?
            "#,
        );
        if cursor.is_some() {
            sql.push_str(
                "  AND (created_at, id) < (SELECT created_at, id FROM appstore_application_listing_rating WHERE id = ? AND tenant_id = ?)
",
            );
        }
        sql.push_str(
            "ORDER BY created_at DESC, id DESC
",
        );
        sql.push_str(
            "LIMIT ?
",
        );

        let adapted = self.db.adapt_sql(&sql);
        let mut q = self
            .db
            .query_as::<ListingRatingRow>(&adapted)
            .bind(&context.tenant_id)
            .bind(listing_id.as_str());
        if let Some(cursor_id) = cursor {
            q = q.bind(cursor_id).bind(&context.tenant_id);
        }
        q = q.bind(limit);

        let rows = q
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        rows.into_iter()
            .map(map_listing_rating_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn upsert_rating(
        &self,
        context: &AppstoreRequestContext,
        rating: &ListingRating,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(&self.db.adapt_sql(
                r#"
                INSERT INTO appstore_application_listing_rating (
                    id, tenant_id, organization_id, listing_id, user_id, rating, title,
                    created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
                ON CONFLICT (tenant_id, listing_id, user_id) DO UPDATE SET
                    rating = EXCLUDED.rating,
                    title = EXCLUDED.title,
                    updated_at = EXCLUDED.updated_at
                "#,
            ))
            .bind(&rating.id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(rating.listing_id.as_str())
            .bind(&rating.user_id)
            .bind(rating.rating)
            .bind(rating.title.as_deref().unwrap_or(""))
            .bind(rating.created_at)
            .bind(rating.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }

    async fn recompute_listing_rating_stats(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(&self.db.adapt_sql(
                r#"
                UPDATE appstore_application_listing
                SET average_rating = (
                        SELECT ROUND(AVG(rating)::numeric, 1)::text
                        FROM appstore_application_listing_rating
                        WHERE tenant_id = ? AND listing_id = ?
                    ),
                    rating_count = (
                        SELECT COUNT(*)
                        FROM appstore_application_listing_rating
                        WHERE tenant_id = ? AND listing_id = ?
                    ),
                    updated_at = ?
                WHERE tenant_id = ? AND id = ?
                "#,
            ))
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .bind(chrono::Utc::now())
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(())
    }

    async fn find_publisher_member_role(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        user_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<(String,)>(&self.db.adapt_sql(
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
            ))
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
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(row.map(|(role,)| role))
    }

    async fn find_listing_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
    ) -> Result<ListingVisibilityPolicy, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ListingVisibilityPolicyRow>(&self.db.adapt_sql(
                r#"SELECT role_restriction_enabled, version, updated_at, updated_by
                   FROM appstore_listing_visibility_policy WHERE tenant_id = ?"#,
            ))
            .bind(&context.tenant_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(match row {
            Some(row) => ListingVisibilityPolicy {
                role_restriction_enabled: row.role_restriction_enabled,
                version: row.version,
                updated_at: row.updated_at.to_rfc3339(),
                updated_by: row.updated_by,
            },
            None => ListingVisibilityPolicy::default(),
        })
    }

    async fn update_listing_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
        expected_version: i64,
        role_restriction_enabled: bool,
    ) -> Result<ListingVisibilityPolicy, AppstoreServiceError> {
        let now = Utc::now();
        let updated_by = if context.user_id.trim().is_empty() {
            "0".to_string()
        } else {
            context.user_id.clone()
        };
        let result = if expected_version == 1 {
            // The effective default for a tenant without a row is version 1;
            // the first successful update therefore creates version 2.
            self.db
                .query(&self.db.adapt_sql(
                    r#"INSERT INTO appstore_listing_visibility_policy
                       (tenant_id, role_restriction_enabled, version, updated_at, updated_by)
                       VALUES (?, ?, 2, ?, ?)
                       ON CONFLICT (tenant_id) DO UPDATE SET
                         role_restriction_enabled = EXCLUDED.role_restriction_enabled,
                         version = appstore_listing_visibility_policy.version + 1,
                         updated_at = EXCLUDED.updated_at,
                         updated_by = EXCLUDED.updated_by
                       WHERE appstore_listing_visibility_policy.version = ?"#,
                ))
                .bind(&context.tenant_id)
                .bind(role_restriction_enabled)
                .bind(now)
                .bind(&updated_by)
                .bind(expected_version)
                .execute_unified(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?
        } else {
            self.db
                .query(&self.db.adapt_sql(
                    r#"UPDATE appstore_listing_visibility_policy
                       SET role_restriction_enabled = ?, version = version + 1,
                           updated_at = ?, updated_by = ?
                       WHERE tenant_id = ? AND version = ?"#,
                ))
                .bind(role_restriction_enabled)
                .bind(now)
                .bind(&updated_by)
                .bind(&context.tenant_id)
                .bind(expected_version)
                .execute_unified(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?
        };
        if result.rows_affected() == 0 {
            return Err(AppstoreServiceError::Conflict(format!(
                "Listing visibility policy version mismatch: expected {expected_version}"
            )));
        }
        self.find_listing_visibility_policy(context).await
    }

    async fn replace_listing_role_grants(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        expected_version: i32,
        role_codes: &[String],
    ) -> Result<i32, AppstoreServiceError> {
        let role_restricted = !role_codes.is_empty();
        let now = Utc::now();
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        let updated = self
            .db
            .query(&self.db.adapt_sql(
                r#"UPDATE appstore_application_listing
                   SET role_restricted = ?, version = version + 1, updated_at = ?
                 WHERE tenant_id = ? AND organization_id = ? AND id = ? AND version = ? AND deleted_at IS NULL"#,
            ))
            .bind(role_restricted)
            .bind(now)
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(listing_id.as_str())
            .bind(expected_version)
            .execute_tx(&mut tx)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        if updated.rows_affected() == 0 {
            let _ = tx.rollback().await;
            return Err(AppstoreServiceError::Conflict(format!(
                "Listing version mismatch: expected {expected_version}"
            )));
        }
        self.db
            .query(&self.db.adapt_sql(
                "DELETE FROM appstore_listing_visibility_grant WHERE tenant_id = ? AND listing_id = ?",
            ))
            .bind(&context.tenant_id)
            .bind(listing_id.as_str())
            .execute_tx(&mut tx)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        for role_code in role_codes {
            self.db
                .query(&self.db.adapt_sql(
                    r#"INSERT INTO appstore_listing_visibility_grant
                       (tenant_id, listing_id, role_code, created_at)
                       VALUES (?, ?, ?, ?)"#,
                ))
                .bind(&context.tenant_id)
                .bind(listing_id.as_str())
                .bind(role_code)
                .bind(now)
                .execute_tx(&mut tx)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        }
        tx.commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(expected_version + 1)
    }

    async fn find_listing_role_grants(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: &[String],
    ) -> Result<HashMap<String, Vec<String>>, AppstoreServiceError> {
        if listing_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let placeholders = listing_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            r#"SELECT listing_id, role_code FROM appstore_listing_visibility_grant
               WHERE tenant_id = ? AND listing_id IN ({placeholders})
               ORDER BY listing_id ASC, role_code ASC"#
        );
        let mut query = self
            .db
            .query_as::<(String, String)>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id);
        for listing_id in listing_ids {
            query = query.bind(listing_id);
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        let mut grants: HashMap<String, Vec<String>> = HashMap::new();
        for (listing_id, role_code) in rows {
            grants.entry(listing_id).or_default().push(role_code);
        }
        Ok(grants)
    }

    async fn listing_role_visibility_allows(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> Result<bool, AppstoreServiceError> {
        let roles = match self.db.dialect {
            crate::db::dialect::AppstoreSqlDialect::Postgres => {
                "SELECT jsonb_array_elements_text(?::jsonb)"
            }
            crate::db::dialect::AppstoreSqlDialect::Sqlite => "SELECT value FROM json_each(?)",
        };
        let sql = format!(
            r#"SELECT CAST((CASE
                 WHEN NOT EXISTS (
                   SELECT 1 FROM appstore_listing_visibility_policy p
                   WHERE p.tenant_id = l.tenant_id AND p.role_restriction_enabled = TRUE
                 ) THEN 1
                 WHEN l.role_restricted = FALSE THEN 1
                 WHEN EXISTS (
                   SELECT 1 FROM appstore_listing_visibility_grant g
                   WHERE g.tenant_id = l.tenant_id AND g.listing_id = l.id
                     AND g.role_code IN ({roles})
                 ) THEN 1
                 ELSE 0
               END) AS BIGINT)
               FROM appstore_application_listing l
               WHERE l.tenant_id = ? AND l.id = ? AND l.deleted_at IS NULL"#
        );
        let row: Option<(i64,)> = self
            .db
            .query_as::<(i64,)>(&self.db.adapt_sql(&sql))
            .bind(viewer_roles_json(&context.role_codes))
            .bind(&context.tenant_id)
            .bind(listing.id.as_str())
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(row.is_some_and(|(allowed,)| allowed != 0))
    }
}
