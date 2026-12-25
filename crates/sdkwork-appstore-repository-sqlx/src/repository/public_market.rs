//! Public-market clone helpers shared by the listing and catalog repositories.
//!
//! The public market is the verified tenant's tenant-global bucket
//! (`organization_id = '0'`). Importing clones selected records into the
//! caller's resolved organization without mutating the public source rows.

use chrono::{DateTime, Utc};
use sqlx::FromRow;

use crate::db::columns::{
    columns_csv, APPSTORE_LISTING_COLUMNS, APPSTORE_RELEASE_ARTIFACT_COLUMNS,
    APPSTORE_RELEASE_COLUMNS,
};
use crate::db::rows::{CategoryRow, ListingRow, ReleaseArtifactRow, ReleaseRow};
use crate::executor::AppstoreTransaction;
use crate::pool::AppstoreSqlxDb;

/// Repository-neutral clone error mapped onto each service's typed error.
#[derive(Debug, Clone)]
pub enum PublicMarketError {
    NotFound(String),
    Conflict(String),
    InvalidState(String),
    ValidationFailed(String),
    Internal(String),
}

/// Map the neutral clone error onto the catalog service error enum.
pub fn map_to_catalog_error(
    error: PublicMarketError,
) -> sdkwork_appstore_catalog_service::error::AppstoreServiceError {
    use sdkwork_appstore_catalog_service::error::AppstoreServiceError;
    match error {
        PublicMarketError::NotFound(message) => AppstoreServiceError::NotFound(message),
        PublicMarketError::Conflict(message) => AppstoreServiceError::Conflict(message),
        PublicMarketError::InvalidState(message) => AppstoreServiceError::InvalidState(message),
        PublicMarketError::ValidationFailed(message) => {
            AppstoreServiceError::ValidationFailed(message)
        }
        PublicMarketError::Internal(message) => AppstoreServiceError::Internal(message),
    }
}

/// Map the neutral clone error onto the listing service error enum.
pub fn map_to_listing_error(
    error: PublicMarketError,
) -> sdkwork_appstore_listing_service::error::AppstoreServiceError {
    use sdkwork_appstore_listing_service::error::AppstoreServiceError;
    match error {
        PublicMarketError::NotFound(message) => AppstoreServiceError::NotFound(message),
        PublicMarketError::Conflict(message) => AppstoreServiceError::Conflict(message),
        PublicMarketError::InvalidState(message) => AppstoreServiceError::InvalidState(message),
        PublicMarketError::ValidationFailed(message) => {
            AppstoreServiceError::ValidationFailed(message)
        }
        PublicMarketError::Internal(message) => AppstoreServiceError::Internal(message),
    }
}

#[derive(Debug, Clone, FromRow)]
struct ListingIdRow {
    id: String,
}

#[derive(Debug, Clone, FromRow)]
struct ListingLocalizationCopyRow {
    id: String,
    locale: String,
    display_name: String,
    subtitle: Option<String>,
    short_description: String,
    full_description: String,
    whats_new_summary: Option<String>,
    keywords_json: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
struct ListingMediaCopyRow {
    id: String,
    media_role: String,
    media_resource_id: String,
    drive_node_id: Option<String>,
    platform_scope: String,
    sort_order: i32,
    locale: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
struct CategoryBindingCopyRow {
    category_id: String,
    is_primary: i32,
}

#[derive(Debug, Clone, FromRow)]
struct CategoryLocalizationCopyRow {
    id: String,
    locale: String,
    display_name: String,
    description: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
struct ReleaseNoteCopyRow {
    locale: String,
    release_notes: String,
}

fn db_error(error: impl std::fmt::Display) -> PublicMarketError {
    PublicMarketError::Internal(format!("Database error: {error}"))
}

/// Find the organization-owned listing that corresponds to a public listing
/// (same listing slug), or clone the public listing into the organization.
pub async fn resolve_or_clone_public_listing_for_org(
    db: &AppstoreSqlxDb,
    tx: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    organization_id: &str,
    public_listing_id: &str,
) -> Result<String, PublicMarketError> {
    let source = load_public_listing(db, tx, tenant_id, public_listing_id).await?;
    let existing = db
        .query_as::<ListingIdRow>(&format!(
            "SELECT id FROM appstore_application_listing \
             WHERE tenant_id = ? AND organization_id = ? AND listing_slug = ? AND deleted_at IS NULL LIMIT 1"
        ))
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&source.listing_slug)
        .fetch_optional_tx(tx)
        .await
        .map_err(db_error)?;
    if let Some(existing) = existing {
        return Ok(existing.id);
    }
    clone_listing_rows(db, tx, tenant_id, organization_id, &source).await
}

/// Clone one public listing into `organization_id`, returning the new listing
/// id. Any existing organization listing sharing its listing number, slug, or
/// app key is a conflict.
pub async fn clone_public_listing_for_org(
    db: &AppstoreSqlxDb,
    tx: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    organization_id: &str,
    public_listing_id: &str,
) -> Result<String, PublicMarketError> {
    let source = load_public_listing(db, tx, tenant_id, public_listing_id).await?;
    let conflict = db
        .query_as::<ListingIdRow>(
            "SELECT id FROM appstore_application_listing \
             WHERE tenant_id = ? AND organization_id = ? AND deleted_at IS NULL \
               AND (listing_slug = ? OR listing_no = ? OR app_key = ?) LIMIT 1",
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&source.listing_slug)
        .bind(&source.listing_no)
        .bind(&source.app_key)
        .fetch_optional_tx(tx)
        .await
        .map_err(db_error)?;
    if conflict.is_some() {
        return Err(PublicMarketError::Conflict(format!(
            "listing already exists in this organization: {}",
            source.listing_slug
        )));
    }
    clone_listing_rows(db, tx, tenant_id, organization_id, &source).await
}

async fn load_public_listing(
    db: &AppstoreSqlxDb,
    tx: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    public_listing_id: &str,
) -> Result<ListingRow, PublicMarketError> {
    let sql = format!(
        "SELECT {} FROM appstore_application_listing \
         WHERE id = ? AND tenant_id = ? AND organization_id = '0' \
           AND deleted_at IS NULL AND listing_status IN ('active', 'published')",
        columns_csv(APPSTORE_LISTING_COLUMNS)
    );
    db.query_as::<ListingRow>(&sql)
        .bind(public_listing_id)
        .bind(tenant_id)
        .fetch_optional_tx(tx)
        .await
        .map_err(db_error)?
        .ok_or_else(|| {
            PublicMarketError::NotFound(format!("public listing not found: {public_listing_id}"))
        })
}

async fn clone_listing_rows(
    db: &AppstoreSqlxDb,
    tx: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    organization_id: &str,
    source: &ListingRow,
) -> Result<String, PublicMarketError> {
    let now = Utc::now();
    let new_app_id =
        clone_listing_application(db, tx, tenant_id, organization_id, source, now).await?;
    let primary_category_id = match source.primary_category_id.as_deref() {
        Some(category_id) => {
            ensure_org_category(db, tx, tenant_id, organization_id, category_id).await?
        }
        None => None,
    };
    let new_listing_id = sdkwork_utils_rust::uuid();
    db.query(
        "INSERT INTO appstore_application_listing (\
            id, tenant_id, organization_id, publisher_id, listing_no, app_id, app_key, \
            listing_slug, listing_type, pricing_model, listing_status, storefront_visibility, \
            review_status, primary_category_id, default_locale, age_rating_code, \
            content_rating_json, official_website_url, support_url, privacy_policy_url, \
            comments_thread_id, commerce_product_id, current_release_id, featured_score, \
            download_count, average_rating, rating_count, version, role_restricted, \
            submitted_at, published_at, delisted_at, deleted_at, created_at, updated_at\
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&new_listing_id)
    .bind(tenant_id)
    .bind(organization_id)
    .bind(&source.publisher_id)
    .bind(&source.listing_no)
    .bind(&new_app_id)
    .bind(&source.app_key)
    .bind(&source.listing_slug)
    .bind(&source.listing_type)
    .bind(&source.pricing_model)
    .bind(&source.listing_status)
    .bind(&source.storefront_visibility)
    .bind(&source.review_status)
    .bind(&primary_category_id)
    .bind(&source.default_locale)
    .bind(&source.age_rating_code)
    .bind(&source.content_rating_json)
    .bind(&source.official_website_url)
    .bind(&source.support_url)
    .bind(&source.privacy_policy_url)
    .bind(&source.comments_thread_id)
    .bind(&source.commerce_product_id)
    .bind(None::<String>)
    .bind(source.featured_score)
    .bind(source.download_count)
    .bind(&source.average_rating)
    .bind(source.rating_count)
    .bind(1_i32)
    .bind(false)
    .bind(source.submitted_at)
    .bind(source.published_at)
    .bind(source.delisted_at)
    .bind(None::<DateTime<Utc>>)
    .bind(now)
    .bind(now)
    .execute_tx(tx)
    .await
    .map_err(db_error)?;

    let localizations = db
        .query_as::<ListingLocalizationCopyRow>(
            "SELECT id, locale, display_name, subtitle, short_description, full_description, \
                    whats_new_summary, keywords_json, created_at, updated_at \
             FROM appstore_application_listing_localization \
             WHERE tenant_id = ? AND organization_id = '0' AND listing_id = ? ORDER BY id ASC",
        )
        .bind(tenant_id)
        .bind(&source.id)
        .fetch_all_tx(tx)
        .await
        .map_err(db_error)?;
    for localization in localizations {
        db.query(
            "INSERT INTO appstore_application_listing_localization (\
                id, tenant_id, organization_id, listing_id, locale, display_name, subtitle, \
                short_description, full_description, whats_new_summary, keywords_json, \
                created_at, updated_at\
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(sdkwork_utils_rust::uuid())
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&new_listing_id)
        .bind(&localization.locale)
        .bind(&localization.display_name)
        .bind(&localization.subtitle)
        .bind(&localization.short_description)
        .bind(&localization.full_description)
        .bind(&localization.whats_new_summary)
        .bind(&localization.keywords_json)
        .bind(now)
        .bind(now)
        .execute_tx(tx)
        .await
        .map_err(db_error)?;
    }

    let media = db
        .query_as::<ListingMediaCopyRow>(
            "SELECT id, media_role, media_resource_id, drive_node_id, platform_scope, \
                    sort_order, locale, created_at, updated_at \
             FROM appstore_application_listing_media \
             WHERE tenant_id = ? AND organization_id = '0' AND listing_id = ? ORDER BY id ASC",
        )
        .bind(tenant_id)
        .bind(&source.id)
        .fetch_all_tx(tx)
        .await
        .map_err(db_error)?;
    for entry in media {
        db.query(
            "INSERT INTO appstore_application_listing_media (\
                id, tenant_id, organization_id, listing_id, media_role, media_resource_id, \
                drive_node_id, platform_scope, sort_order, locale, created_at, updated_at\
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(sdkwork_utils_rust::uuid())
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&new_listing_id)
        .bind(&entry.media_role)
        .bind(&entry.media_resource_id)
        .bind(&entry.drive_node_id)
        .bind(&entry.platform_scope)
        .bind(entry.sort_order)
        .bind(&entry.locale)
        .bind(now)
        .bind(now)
        .execute_tx(tx)
        .await
        .map_err(db_error)?;
    }

    let bindings = db
        .query_as::<CategoryBindingCopyRow>(
            "SELECT category_id, is_primary FROM appstore_application_listing_category_binding \
             WHERE tenant_id = ? AND listing_id = ? ORDER BY id ASC",
        )
        .bind(tenant_id)
        .bind(&source.id)
        .fetch_all_tx(tx)
        .await
        .map_err(db_error)?;
    let mut primary_binding = None;
    for binding in bindings {
        let mapped_category_id =
            ensure_org_category(db, tx, tenant_id, organization_id, &binding.category_id).await?;
        let Some(mapped_category_id) = mapped_category_id else {
            continue;
        };
        let is_primary = binding.is_primary != 0;
        if is_primary {
            primary_binding = Some(mapped_category_id.clone());
        }
        db.query(
            "INSERT INTO appstore_application_listing_category_binding (\
                id, tenant_id, listing_id, category_id, is_primary, created_at\
             ) VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(sdkwork_utils_rust::uuid())
        .bind(tenant_id)
        .bind(&new_listing_id)
        .bind(&mapped_category_id)
        .bind(if is_primary { 1_i32 } else { 0_i32 })
        .bind(now)
        .execute_tx(tx)
        .await
        .map_err(db_error)?;
    }

    if primary_category_id.is_none() {
        if let Some(primary_binding) = primary_binding {
            db.query(
                "UPDATE appstore_application_listing SET primary_category_id = ? \
                 WHERE tenant_id = ? AND organization_id = ? AND id = ?",
            )
            .bind(&primary_binding)
            .bind(tenant_id)
            .bind(organization_id)
            .bind(&new_listing_id)
            .execute_tx(tx)
            .await
            .map_err(db_error)?;
        }
    }

    // Clone releases, their artifacts and release-note localizations.
    let releases = db
        .query_as::<ReleaseRow>(&format!(
            "SELECT {} FROM appstore_application_release \
             WHERE tenant_id = ? AND organization_id = '0' AND listing_id = ? ORDER BY id ASC",
            columns_csv(APPSTORE_RELEASE_COLUMNS)
        ))
        .bind(tenant_id)
        .bind(&source.id)
        .fetch_all_tx(tx)
        .await
        .map_err(db_error)?;
    let mut release_map: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    let mut first_release_id: Option<String> = None;
    for release in releases {
        let new_release_id = sdkwork_utils_rust::uuid();
        release_map.insert(release.id.clone(), new_release_id.clone());
        if first_release_id.is_none() && release.release_status == "published" {
            first_release_id = Some(new_release_id.clone());
        }
        db.query(
            "INSERT INTO appstore_application_release (\
                id, tenant_id, organization_id, listing_id, release_no, channel_id, \
                version_name, version_code, build_number, release_status, minimum_os_version, \
                release_notes_default_locale, manifest_snapshot_json, submitted_at, approved_at, \
                published_at, retired_at, version, created_at, updated_at\
             ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&new_release_id)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&new_listing_id)
        .bind(&release.release_no)
        .bind(&release.channel_id)
        .bind(&release.version_name)
        .bind(&release.version_code)
        .bind(&release.build_number)
        .bind(&release.release_status)
        .bind(&release.minimum_os_version)
        .bind(&release.release_notes_default_locale)
        .bind(&release.manifest_snapshot_json)
        .bind(release.submitted_at)
        .bind(release.approved_at)
        .bind(release.published_at)
        .bind(release.retired_at)
        .bind(release.version)
        .bind(now)
        .bind(now)
        .execute_tx(tx)
        .await
        .map_err(db_error)?;

        let artifacts = db
            .query_as::<ReleaseArtifactRow>(&format!(
                "SELECT {} FROM appstore_application_release_artifact \
                 WHERE tenant_id = ? AND organization_id = '0' AND release_id = ? ORDER BY id ASC",
                columns_csv(APPSTORE_RELEASE_ARTIFACT_COLUMNS)
            ))
            .bind(tenant_id)
            .bind(&release.id)
            .fetch_all_tx(tx)
            .await
            .map_err(db_error)?;
        for artifact in artifacts {
            db.query(
                "INSERT INTO appstore_application_release_artifact (\
                    id, tenant_id, organization_id, release_id, artifact_no, platform, \
                    architecture, package_format, artifact_status, drive_node_id, \
                    media_resource_id, file_size_bytes, content_type, checksum_sha256, \
                    signature_snapshot_json, sbom_ref, provenance_ref, min_os_version, \
                    created_at, updated_at\
                 ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(sdkwork_utils_rust::uuid())
            .bind(tenant_id)
            .bind(organization_id)
            .bind(&new_release_id)
            .bind(&artifact.artifact_no)
            .bind(&artifact.platform)
            .bind(&artifact.architecture)
            .bind(&artifact.package_format)
            .bind(&artifact.artifact_status)
            .bind(&artifact.drive_node_id)
            .bind(&artifact.media_resource_id)
            .bind(&artifact.file_size_bytes)
            .bind(&artifact.content_type)
            .bind(&artifact.checksum_sha256)
            .bind(&artifact.signature_snapshot_json)
            .bind(&artifact.sbom_ref)
            .bind(&artifact.provenance_ref)
            .bind(&artifact.min_os_version)
            .bind(now)
            .bind(now)
            .execute_tx(tx)
            .await
            .map_err(db_error)?;
        }

        let notes = db
            .query_as::<ReleaseNoteCopyRow>(
                "SELECT locale, release_notes FROM appstore_application_release_note_localization \
                 WHERE tenant_id = ? AND organization_id = '0' AND release_id = ? ORDER BY id ASC",
            )
            .bind(tenant_id)
            .bind(&release.id)
            .fetch_all_tx(tx)
            .await
            .map_err(db_error)?;
        for note in notes {
            db.query(
                "INSERT INTO appstore_application_release_note_localization (\
                    id, tenant_id, organization_id, release_id, locale, release_notes, \
                    created_at, updated_at\
                 ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(sdkwork_utils_rust::uuid())
            .bind(tenant_id)
            .bind(organization_id)
            .bind(&new_release_id)
            .bind(&note.locale)
            .bind(&note.release_notes)
            .bind(now)
            .bind(now)
            .execute_tx(tx)
            .await
            .map_err(db_error)?;
        }
    }

    let current_release_id = source
        .current_release_id
        .as_ref()
        .and_then(|release_id| release_map.get(release_id).cloned())
        .or(first_release_id);
    if let Some(current_release_id) = current_release_id.as_deref() {
        db.query(
            "UPDATE appstore_application_listing SET current_release_id = ? \
             WHERE tenant_id = ? AND organization_id = ? AND id = ?",
        )
        .bind(current_release_id)
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&new_listing_id)
        .execute_tx(tx)
        .await
        .map_err(db_error)?;
    }

    db.query(
        "UPDATE appstore_application \
         SET current_listing_id = ?, current_release_id = ?, updated_at = ? \
         WHERE id = ? AND tenant_id = ? AND organization_id = ?",
    )
    .bind(&new_listing_id)
    .bind(&current_release_id)
    .bind(now)
    .bind(&new_app_id)
    .bind(tenant_id)
    .bind(organization_id)
    .execute_tx(tx)
    .await
    .map_err(db_error)?;

    Ok(new_listing_id)
}

async fn clone_listing_application(
    db: &AppstoreSqlxDb,
    tx: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    organization_id: &str,
    source: &ListingRow,
    now: DateTime<Utc>,
) -> Result<String, PublicMarketError> {
    let source_app = db
        .query_as::<ListingIdRow>(
            "SELECT id FROM appstore_application \
             WHERE id = ? AND tenant_id = ? AND organization_id = '0' AND deleted_at IS NULL LIMIT 1",
        )
        .bind(&source.app_id)
        .bind(tenant_id)
        .fetch_optional_tx(tx)
        .await
        .map_err(db_error)?;
    if source_app.is_none() {
        // The listing carries no application row (minimal fixtures); keep the
        // source app id reference without fabricating an application record.
        return Ok(source.app_id.clone());
    }
    let existing = db
        .query_as::<ListingIdRow>(
            "SELECT id FROM appstore_application \
             WHERE tenant_id = ? AND organization_id = ? AND app_key = ? AND deleted_at IS NULL LIMIT 1",
        )
        .bind(tenant_id)
        .bind(organization_id)
        .bind(&source.app_key)
        .fetch_optional_tx(tx)
        .await
        .map_err(db_error)?;
    if let Some(existing) = existing {
        return Ok(existing.id);
    }
    let new_app_id = sdkwork_utils_rust::uuid();
    db.query(
        "INSERT INTO appstore_application (\
            id, tenant_id, organization_id, publisher_id, app_no, app_key, app_slug, \
            display_name, default_locale, app_type, runtime_family, runtime_framework, \
            app_status, distribution_status, review_status, monetization_mode, \
            primary_category_id, secondary_category_id, age_rating_code, content_rating_json, \
            official_website_url, support_url, privacy_policy_url, terms_url, icon_media_id, \
            icon, icon_resource_snapshot, resource_list, access_url, config, runtime_status, \
            install_skill, install_config, install_platforms, platforms, release_notes, \
            package_name, bundle_id, store_url, artifact_resource_snapshot, download_count, \
            rating_avg, rating_count, legacy_uuid, owner_user_id, project_id, description, \
            current_listing_id, current_release_id, latest_released_version, \
            manifest_snapshot_json, version, submitted_at, approved_at, released_at, \
            suspended_at, retired_at, deleted_at, created_at, updated_at\
         ) SELECT ?, tenant_id, ?, publisher_id, app_no, app_key, app_slug, display_name, \
                  default_locale, app_type, runtime_family, runtime_framework, app_status, \
                  distribution_status, review_status, monetization_mode, NULL, NULL, \
                  age_rating_code, '{}', official_website_url, support_url, privacy_policy_url, \
                  terms_url, icon_media_id, icon, icon_resource_snapshot, resource_list, \
                  access_url, config, runtime_status, install_skill, install_config, \
                  install_platforms, platforms, release_notes, package_name, bundle_id, \
                  store_url, artifact_resource_snapshot, 0, '0', 0, legacy_uuid, owner_user_id, \
                  project_id, description, NULL, NULL, latest_released_version, \
                  manifest_snapshot_json, 1, submitted_at, approved_at, released_at, \
                  suspended_at, retired_at, NULL, ?, ? \
           FROM appstore_application \
           WHERE id = ? AND tenant_id = ? AND organization_id = '0' AND deleted_at IS NULL",
    )
    .bind(&new_app_id)
    .bind(organization_id)
    .bind(now)
    .bind(now)
    .bind(&source.app_id)
    .bind(tenant_id)
    .execute_tx(tx)
    .await
    .map_err(db_error)?;
    Ok(new_app_id)
}

/// Ensure the organization has a category mirroring the given public category
/// (cloning its public ancestor chain and localizations), returning the
/// organization category id.
pub async fn ensure_org_category(
    db: &AppstoreSqlxDb,
    tx: &mut AppstoreTransaction<'_>,
    tenant_id: &str,
    organization_id: &str,
    public_category_id: &str,
) -> Result<Option<String>, PublicMarketError> {
    let mut chain: Vec<CategoryRow> = Vec::new();
    let mut current = Some(public_category_id.to_string());
    let mut guard = 0usize;
    while let Some(category_id) = current {
        guard += 1;
        if guard > 16 {
            return Err(PublicMarketError::Internal(
                "public category ancestor chain is cyclic or too deep".to_string(),
            ));
        }
        let sql = format!(
            "SELECT {} FROM appstore_category \
             WHERE id = ? AND tenant_id = ? AND organization_id = '0' AND category_status != 'deleted'",
            "id, tenant_id, category_code, parent_category_id, category_level, category_status, sort_order, icon_media_resource_id, created_at, updated_at"
        );
        let Some(category) = db
            .query_as::<CategoryRow>(&sql)
            .bind(&category_id)
            .bind(tenant_id)
            .fetch_optional_tx(tx)
            .await
            .map_err(db_error)?
        else {
            if chain.is_empty() {
                return Ok(None);
            }
            return Err(PublicMarketError::InvalidState(
                "public category parent is missing from the public market".to_string(),
            ));
        };
        current = category.parent_category_id.clone();
        chain.push(category);
    }
    chain.reverse();
    let now = Utc::now();
    let mut mapped_parent_id: Option<String> = None;
    let mut mapped_target: Option<String> = None;
    for source in chain {
        let existing = db
            .query_as::<ListingIdRow>(
                "SELECT id FROM appstore_category \
                 WHERE tenant_id = ? AND organization_id = ? AND category_code = ? LIMIT 1",
            )
            .bind(tenant_id)
            .bind(organization_id)
            .bind(&source.category_code)
            .fetch_optional_tx(tx)
            .await
            .map_err(db_error)?;
        let category_id = if let Some(existing) = existing {
            existing.id
        } else {
            let new_id = sdkwork_utils_rust::uuid();
            db.query(
                "INSERT INTO appstore_category (\
                    id, tenant_id, organization_id, category_code, parent_category_id, \
                    category_level, category_status, sort_order, icon_media_resource_id, \
                    created_at, updated_at\
                 ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&new_id)
            .bind(tenant_id)
            .bind(organization_id)
            .bind(&source.category_code)
            .bind(&mapped_parent_id)
            .bind(source.category_level)
            .bind(&source.category_status)
            .bind(source.sort_order)
            .bind(&source.icon_media_resource_id)
            .bind(now)
            .bind(now)
            .execute_tx(tx)
            .await
            .map_err(db_error)?;
            let localizations = db
                .query_as::<CategoryLocalizationCopyRow>(
                    "SELECT id, locale, display_name, description, created_at, updated_at \
                     FROM appstore_category_localization \
                     WHERE tenant_id = ? AND organization_id = '0' AND category_id = ? ORDER BY id ASC",
                )
                .bind(tenant_id)
                .bind(&source.id)
                .fetch_all_tx(tx)
                .await
                .map_err(db_error)?;
            for localization in localizations {
                db.query(
                    "INSERT INTO appstore_category_localization (\
                        id, tenant_id, organization_id, category_id, locale, display_name, \
                        description, created_at, updated_at\
                     ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(sdkwork_utils_rust::uuid())
                .bind(tenant_id)
                .bind(organization_id)
                .bind(&new_id)
                .bind(&localization.locale)
                .bind(&localization.display_name)
                .bind(&localization.description)
                .bind(now)
                .bind(now)
                .execute_tx(tx)
                .await
                .map_err(db_error)?;
            }
            new_id
        };
        mapped_target = Some(category_id.clone());
        mapped_parent_id = Some(category_id);
    }
    Ok(mapped_target)
}
