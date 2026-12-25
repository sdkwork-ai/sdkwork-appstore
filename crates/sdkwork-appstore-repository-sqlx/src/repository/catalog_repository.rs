use crate::pool::AppstoreSqlxDb;
use crate::visibility::{
    listing_role_predicate, listing_role_restriction_enabled, viewer_roles_json,
};

/// Escapes LIKE wildcards so user input cannot widen the match (e.g. `%`/`_`).
pub(crate) fn escape_like(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

use crate::db::columns::{
    columns_csv, APPSTORE_CATALOG_CHART_SNAPSHOT_COLUMNS, APPSTORE_CATALOG_COLLECTION_COLUMNS,
    APPSTORE_CATALOG_COLLECTION_ITEM_COLUMNS, APPSTORE_CATALOG_COLLECTION_LOCALIZATION_COLUMNS,
    APPSTORE_CATALOG_FEATURED_SLOT_COLUMNS, APPSTORE_CATALOG_SEARCH_HISTORY_COLUMNS,
    APPSTORE_CATALOG_TRENDING_TERM_COLUMNS, APPSTORE_CATEGORY_COLUMNS,
    APPSTORE_CATEGORY_LOCALIZATION_COLUMNS, APPSTORE_LISTING_METRIC_SNAPSHOT_COLUMNS,
};
use crate::db::rows::{
    AppDownloadProfileScanRow, CatalogChartSnapshotRow, CatalogCollectionItemRow,
    CatalogCollectionLocalizationRow, CatalogCollectionRow, CatalogFeaturedSlotRow,
    CatalogSearchHistoryRow, CatalogTrendingTermRow, CategoryLocalizationRow, CategoryRow,
    ExpertCatalogRow, ListingMetricSnapshotRow, ListingSearchRow, ListingSuggestionRow,
};
use crate::mapper::row_mapper::{
    map_category_domain_to_row, map_category_localization_row_to_domain,
    map_category_row_to_domain, map_chart_snapshot_row_to_domain, map_collection_domain_to_row,
    map_collection_item_domain_to_row, map_collection_item_row_to_domain,
    map_collection_localization_row_to_domain, map_collection_row_to_domain,
    map_expert_catalog_row_to_domain, map_featured_slot_domain_to_row,
    map_featured_slot_row_to_domain, map_listing_search_row_to_domain,
    map_metric_snapshot_row_to_domain, map_search_history_row_to_domain,
    map_trending_term_row_to_domain,
};

use sdkwork_appstore_catalog_service::context::AppstoreRequestContext;
use sdkwork_appstore_catalog_service::domain::models::{
    CatalogChartSnapshot, CatalogCollection, CatalogCollectionItem, CatalogCollectionLocalization,
    CatalogFeaturedSlot, Category, CategoryId, CategoryLocalization, CollectionId,
    ExpertCatalogEntry, Feedback, ListingDownloadProfileSummary, ListingMetricSnapshot,
    ListingSummary, OperatorDashboardStats, OperatorSearchAnalytics, PublisherAnalyticsOverview,
    PublisherListingMetricsSummary, SearchHistoryEntry, SearchSuggestion, TrendingTerm,
};
use sdkwork_appstore_catalog_service::error::AppstoreServiceError;
use sdkwork_appstore_catalog_service::ports::repository::{
    CatalogRepositoryPort, ExpertCatalogQuery, ExpertSortOrder,
};

#[derive(Debug, Clone)]
pub struct SqlxCatalogRepository {
    db: AppstoreSqlxDb,
}

impl SqlxCatalogRepository {
    pub fn new(db: AppstoreSqlxDb) -> Self {
        Self { db }
    }

    /// Per-platform scan/delivery links for the given listing apps, keyed by
    /// app id and platform code (appstore_application_platform rows carrying a
    /// `qrUrl` in their config). QR distributions prefer these over the
    /// listing's generic access URL.
    async fn find_platform_links(
        &self,
        context: &AppstoreRequestContext,
        app_ids: &[&str],
    ) -> Result<
        std::collections::HashMap<String, std::collections::BTreeMap<String, String>>,
        AppstoreServiceError,
    > {
        if app_ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let placeholders = app_ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
        let sql = format!(
            r#"SELECT app_id, platform_code, config_json->>'qrUrl' AS qr_url
            FROM appstore_application_platform
            WHERE tenant_id = ? AND app_id IN ({placeholders})
              AND platform_status = 'active'
              AND config_json->>'qrUrl' IS NOT NULL
            ORDER BY app_id ASC, platform_code ASC"#
        );
        let mut query = self
            .db
            .query_as::<(String, String, String)>(self.db.adapt_sql(&sql).as_str())
            .bind(&context.tenant_id);
        for app_id in app_ids.iter().copied() {
            query = query.bind(app_id);
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let mut grouped: std::collections::HashMap<
            String,
            std::collections::BTreeMap<String, String>,
        > = std::collections::HashMap::new();
        for (app_id, platform_code, qr_url) in rows {
            grouped
                .entry(app_id)
                .or_default()
                .insert(platform_code, qr_url);
        }
        Ok(grouped)
    }

    /// Operator-owned scan targets of the given apps, keyed by app id.
    ///
    /// A profile with both targets empty is not returned: the storefront has
    /// nothing to render, and an empty object would only widen the payload.
    async fn find_download_profiles(
        &self,
        context: &AppstoreRequestContext,
        app_ids: &[&str],
    ) -> Result<
        std::collections::HashMap<String, ListingDownloadProfileSummary>,
        AppstoreServiceError,
    > {
        if app_ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let placeholders = app_ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
        let sql = format!(
            r#"SELECT app_id, mobile_app_qr_url, miniprogram_qr_url, miniprogram_platform_code
               FROM appstore_application_download_profile
               WHERE tenant_id = ? AND app_id IN ({placeholders})
                 AND (NULLIF(TRIM(mobile_app_qr_url), '') IS NOT NULL
                      OR NULLIF(TRIM(miniprogram_qr_url), '') IS NOT NULL)"#
        );
        let mut query = self
            .db
            .query_as::<AppDownloadProfileScanRow>(self.db.adapt_sql(&sql).as_str())
            .bind(&context.tenant_id);
        for app_id in app_ids.iter().copied() {
            query = query.bind(app_id);
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let mut profiles = std::collections::HashMap::new();
        for row in rows {
            profiles.insert(
                row.app_id,
                ListingDownloadProfileSummary {
                    mobile_app_qr_url: row
                        .mobile_app_qr_url
                        .filter(|value| !value.trim().is_empty()),
                    miniprogram_qr_url: row
                        .miniprogram_qr_url
                        .filter(|value| !value.trim().is_empty()),
                    miniprogram_platform_code: row.miniprogram_platform_code,
                },
            );
        }
        Ok(profiles)
    }

    /// Attaches platform links and download profiles to listing summaries
    /// produced from search rows.
    async fn attach_platform_links(
        &self,
        context: &AppstoreRequestContext,
        mut summaries: Vec<ListingSummary>,
    ) -> Result<Vec<ListingSummary>, AppstoreServiceError> {
        let app_refs: Vec<&str> = summaries.iter().map(|s| s.app_id.as_str()).collect();
        let links = self.find_platform_links(context, &app_refs).await?;
        let profiles = self.find_download_profiles(context, &app_refs).await?;
        if links.is_empty() && profiles.is_empty() {
            return Ok(summaries);
        }
        for summary in &mut summaries {
            if let Some(app_links) = links.get(&summary.app_id) {
                summary.platform_links = Some(app_links.clone());
            }
            if let Some(profile) = profiles.get(&summary.app_id) {
                summary.download_profile = Some(profile.clone());
            }
        }
        Ok(summaries)
    }
}

/// Resolved organization lane for catalog category rows.
///
/// Authenticated requests carry the server-verified `organization_scope()`
/// (`0` for a TENANT login, the positive organization id for an ORGANIZATION
/// login). Public/unauthenticated storefront reads fall back to the
/// tenant-global `0` lane only; they never read another organization's rows.
fn category_organization_scope(context: &AppstoreRequestContext) -> &str {
    context
        .organization_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("0")
}

/// Resolved organization lane for catalog collection and featured-slot rows.
fn editorial_organization_scope(context: &AppstoreRequestContext) -> &str {
    category_organization_scope(context)
}

#[async_trait::async_trait]
impl CatalogRepositoryPort for SqlxCatalogRepository {
    async fn find_categories(
        &self,
        context: &AppstoreRequestContext,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Category>, AppstoreServiceError> {
        // Operator `sort_order` is the storefront order, so it leads the cursor
        // too. The cursor is the opaque `"{sort_order}:{category_id}"` pair
        // produced by the catalog service; `(sort_order, id)` stays a strict
        // total order and keeps cursor paging from skipping rows that share an
        // order value.
        let rows = if let Some(cursor_value) = cursor {
            let (cursor_sort_order, cursor_id) = parse_category_cursor(cursor_value);
            self.db
                .query_as::<CategoryRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = ? AND category_status != 'deleted'
                  AND (sort_order > ? OR (sort_order = ? AND id > ?))
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATEGORY_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(category_organization_scope(context))
                .bind(cursor_sort_order)
                .bind(cursor_sort_order)
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            self.db
                .query_as::<CategoryRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = ? AND category_status != 'deleted'
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATEGORY_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(category_organization_scope(context))
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        rows.into_iter()
            .map(map_category_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_category_children(
        &self,
        context: &AppstoreRequestContext,
        parent_id: Option<&str>,
        root_only: bool,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Category>, AppstoreServiceError> {
        // The operator cascade pages one level at a time: roots first, then the
        // direct children of the selected node. `(sort_order, id)` stays the
        // strict cursor order inside that scope.
        let scope = if root_only {
            "parent_category_id IS NULL"
        } else if parent_id.is_some() {
            "parent_category_id = ?"
        } else {
            "1 = 1"
        };
        let rows = if let Some(cursor_value) = cursor {
            let (cursor_sort_order, cursor_id) = parse_category_cursor(cursor_value);
            let mut query = self.db.query_as::<CategoryRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = ? AND category_status != 'deleted' AND {scope}
                  AND (sort_order > ? OR (sort_order = ? AND id > ?))
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATEGORY_COLUMNS)
            ));
            query = query.bind(&context.tenant_id);
            query = query.bind(category_organization_scope(context));
            if let Some(parent_id) = parent_id {
                if !root_only {
                    query = query.bind(parent_id);
                }
            }
            query
                .bind(cursor_sort_order)
                .bind(cursor_sort_order)
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            let mut query = self.db.query_as::<CategoryRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = ? AND category_status != 'deleted' AND {scope}
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATEGORY_COLUMNS)
            ));
            query = query.bind(&context.tenant_id);
            query = query.bind(category_organization_scope(context));
            if let Some(parent_id) = parent_id {
                if !root_only {
                    query = query.bind(parent_id);
                }
            }
            query
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        rows.into_iter()
            .map(map_category_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_active_categories(
        &self,
        context: &AppstoreRequestContext,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Category>, AppstoreServiceError> {
        // Storefront paging must apply the status filter in SQL; filtering the
        // page after LIMIT discards active rows and corrupts the cursor.
        let rows = if let Some(cursor_value) = cursor {
            let (cursor_sort_order, cursor_id) = parse_category_cursor(cursor_value);
            self.db
                .query_as::<CategoryRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = ? AND category_status = 'active'
                  AND (sort_order > ? OR (sort_order = ? AND id > ?))
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATEGORY_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(category_organization_scope(context))
                .bind(cursor_sort_order)
                .bind(cursor_sort_order)
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            self.db
                .query_as::<CategoryRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = ? AND category_status = 'active'
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATEGORY_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(category_organization_scope(context))
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        rows.into_iter()
            .map(map_category_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_category_by_id(
        &self,
        context: &AppstoreRequestContext,
        category_id: &CategoryId,
    ) -> Result<Option<Category>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CategoryRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_category
            WHERE id = ? AND tenant_id = ? AND organization_id = ? AND category_status != 'deleted'
            "#,
                columns_csv(APPSTORE_CATEGORY_COLUMNS)
            ))
            .bind(category_id.as_str())
            .bind(&context.tenant_id)
            .bind(category_organization_scope(context))
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_category_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_category_by_code(
        &self,
        context: &AppstoreRequestContext,
        category_code: &str,
    ) -> Result<Option<Category>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CategoryRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_category
            WHERE category_code = ? AND tenant_id = ? AND organization_id = ?
            "#,
                columns_csv(APPSTORE_CATEGORY_COLUMNS)
            ))
            .bind(category_code)
            .bind(&context.tenant_id)
            .bind(category_organization_scope(context))
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_category_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_category_localizations(
        &self,
        context: &AppstoreRequestContext,
        category_id: &CategoryId,
    ) -> Result<Vec<CategoryLocalization>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<CategoryLocalizationRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_category_localization
            WHERE category_id = ? AND tenant_id = ? AND organization_id = ?
            "#,
                columns_csv(APPSTORE_CATEGORY_LOCALIZATION_COLUMNS)
            ))
            .bind(category_id.as_str())
            .bind(&context.tenant_id)
            .bind(category_organization_scope(context))
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_category_localization_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_category_localizations_for_ids(
        &self,
        context: &AppstoreRequestContext,
        category_ids: &[CategoryId],
    ) -> Result<
        std::collections::HashMap<CategoryId, Vec<CategoryLocalization>>,
        AppstoreServiceError,
    > {
        if category_ids.is_empty() {
            return Ok(std::collections::HashMap::new());
        }
        let placeholders = vec!["?"; category_ids.len()].join(", ");
        let mut query = self
            .db
            .query_as::<CategoryLocalizationRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_category_localization
            WHERE tenant_id = ? AND organization_id = ? AND category_id IN ({placeholders})
            ORDER BY category_id ASC, locale ASC
            "#,
                columns_csv(APPSTORE_CATEGORY_LOCALIZATION_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(category_organization_scope(context));
        for category_id in category_ids {
            query = query.bind(category_id.as_str());
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        let mut grouped: std::collections::HashMap<CategoryId, Vec<CategoryLocalization>> =
            std::collections::HashMap::new();
        for row in rows {
            let localization = map_category_localization_row_to_domain(row)
                .map_err(AppstoreServiceError::Internal)?;
            grouped
                .entry(localization.category_id.clone())
                .or_default()
                .push(localization);
        }
        Ok(grouped)
    }

    async fn insert_category(
        &self,
        context: &AppstoreRequestContext,
        category: &Category,
    ) -> Result<(), AppstoreServiceError> {
        let status = map_category_domain_to_row(category);

        self.db
            .query(
                r#"
            INSERT INTO appstore_category (
                id, tenant_id, organization_id, category_code, parent_category_id, category_level,
                category_status, sort_order, icon_media_resource_id, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            )
            .bind(category.id.as_str())
            .bind(&context.tenant_id)
            .bind(category_organization_scope(context))
            .bind(&category.category_code)
            .bind(&category.parent_category_id)
            .bind(category.category_level)
            .bind(&status)
            .bind(category.sort_order)
            .bind(&category.icon_media_resource_id)
            .bind(category.created_at)
            .bind(category.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_category(
        &self,
        context: &AppstoreRequestContext,
        category: &Category,
    ) -> Result<(), AppstoreServiceError> {
        let status = map_category_domain_to_row(category);

        self.db
            .query(
                r#"
            UPDATE appstore_category
            SET category_code = ?, parent_category_id = ?, category_level = ?,
                category_status = ?, sort_order = ?, icon_media_resource_id = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ?
            "#,
            )
            .bind(&category.category_code)
            .bind(&category.parent_category_id)
            .bind(category.category_level)
            .bind(&status)
            .bind(category.sort_order)
            .bind(&category.icon_media_resource_id)
            .bind(category.updated_at)
            .bind(category.id.as_str())
            .bind(&context.tenant_id)
            .bind(category_organization_scope(context))
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_category_levels(
        &self,
        context: &AppstoreRequestContext,
        levels: &[(String, i32)],
    ) -> Result<(), AppstoreServiceError> {
        if levels.is_empty() {
            return Ok(());
        }
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        let now = chrono::Utc::now();
        for (category_id, level) in levels {
            self.db
                .query(
                    r#"
                UPDATE appstore_category
                SET category_level = ?, updated_at = ?
                WHERE id = ? AND tenant_id = ? AND organization_id = ? AND category_status != 'deleted'
                "#,
                )
                .bind(level)
                .bind(now)
                .bind(category_id)
                .bind(&context.tenant_id)
                .bind(category_organization_scope(context))
                .execute_tx(&mut tx)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        }
        tx.commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(())
    }

    async fn upsert_category_localization(
        &self,
        context: &AppstoreRequestContext,
        localization: &CategoryLocalization,
    ) -> Result<(), AppstoreServiceError> {
        self.db.query(
            r#"
            INSERT INTO appstore_category_localization (
                id, tenant_id, organization_id, category_id, locale, display_name, description, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (tenant_id, organization_id, category_id, locale) DO UPDATE SET
                display_name = excluded.display_name,
                description = excluded.description,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&localization.id)
        .bind(&context.tenant_id)
        .bind(category_organization_scope(context))
        .bind(localization.category_id.as_str())
        .bind(&localization.locale)
        .bind(&localization.display_name)
        .bind(&localization.description)
        .bind(localization.created_at)
        .bind(localization.updated_at)
        .execute_unified(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_collections(
        &self,
        context: &AppstoreRequestContext,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<CatalogCollection>, AppstoreServiceError> {
        let rows = if let Some(cursor_id) = cursor {
            self.db
                .query_as::<CatalogCollectionRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_catalog_collection
                WHERE tenant_id = ? AND organization_id = ? AND collection_status != 'archived'
                  AND (
                    created_at < (SELECT c.created_at FROM appstore_catalog_collection c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?)
                    OR (created_at = (SELECT c.created_at FROM appstore_catalog_collection c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) AND id < ?)
                  )
                ORDER BY created_at DESC, id DESC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            self.db
                .query_as::<CatalogCollectionRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_catalog_collection
                WHERE tenant_id = ? AND organization_id = ? AND collection_status != 'archived'
                ORDER BY created_at DESC, id DESC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        rows.into_iter()
            .map(map_collection_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_collection_by_id(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> Result<Option<CatalogCollection>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CatalogCollectionRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_collection
            WHERE id = ? AND tenant_id = ? AND organization_id = ?
            "#,
                columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
            ))
            .bind(collection_id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_collection_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_collection_by_code(
        &self,
        context: &AppstoreRequestContext,
        collection_code: &str,
    ) -> Result<Option<CatalogCollection>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CatalogCollectionRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_collection
            WHERE collection_code = ? AND tenant_id = ? AND organization_id = ?
            "#,
                columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
            ))
            .bind(collection_code)
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_collection_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_collection_localizations(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> Result<Vec<CatalogCollectionLocalization>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<CatalogCollectionLocalizationRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_collection_localization
            WHERE collection_id = ? AND tenant_id = ? AND organization_id = ?
            "#,
                columns_csv(APPSTORE_CATALOG_COLLECTION_LOCALIZATION_COLUMNS)
            ))
            .bind(collection_id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_collection_localization_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_collection_items(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> Result<Vec<CatalogCollectionItem>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<CatalogCollectionItemRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_collection_item
            WHERE collection_id = ? AND tenant_id = ? AND organization_id = ?
            ORDER BY sort_order ASC
            "#,
                columns_csv(APPSTORE_CATALOG_COLLECTION_ITEM_COLUMNS)
            ))
            .bind(collection_id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_collection_item_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn insert_collection(
        &self,
        context: &AppstoreRequestContext,
        collection: &CatalogCollection,
    ) -> Result<(), AppstoreServiceError> {
        let (collection_type, collection_status, audience_scope) =
            map_collection_domain_to_row(collection);

        self.db
            .query(
                r#"
            INSERT INTO appstore_catalog_collection (
                id, tenant_id, organization_id, collection_code, collection_type, collection_status,
                audience_scope, sort_order, cover_media_resource_id, starts_at, ends_at,
                created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            )
            .bind(collection.id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .bind(&collection.collection_code)
            .bind(&collection_type)
            .bind(&collection_status)
            .bind(&audience_scope)
            .bind(collection.sort_order)
            .bind(&collection.cover_media_resource_id)
            .bind(collection.starts_at)
            .bind(collection.ends_at)
            .bind(collection.created_at)
            .bind(collection.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn update_collection(
        &self,
        context: &AppstoreRequestContext,
        collection: &CatalogCollection,
    ) -> Result<(), AppstoreServiceError> {
        let (collection_type, collection_status, audience_scope) =
            map_collection_domain_to_row(collection);

        self.db
            .query(
                r#"
            UPDATE appstore_catalog_collection
            SET collection_code = ?, collection_type = ?, collection_status = ?,
                audience_scope = ?, sort_order = ?, cover_media_resource_id = ?,
                starts_at = ?, ends_at = ?, updated_at = ?
            WHERE id = ? AND tenant_id = ? AND organization_id = ?
            "#,
            )
            .bind(&collection.collection_code)
            .bind(&collection_type)
            .bind(&collection_status)
            .bind(&audience_scope)
            .bind(collection.sort_order)
            .bind(&collection.cover_media_resource_id)
            .bind(collection.starts_at)
            .bind(collection.ends_at)
            .bind(collection.updated_at)
            .bind(collection.id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn upsert_collection_localization(
        &self,
        context: &AppstoreRequestContext,
        localization: &CatalogCollectionLocalization,
    ) -> Result<(), AppstoreServiceError> {
        self.db.query(
            r#"
            INSERT INTO appstore_catalog_collection_localization (
                id, tenant_id, organization_id, collection_id, locale, display_name, description, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (tenant_id, organization_id, collection_id, locale) DO UPDATE SET
                display_name = excluded.display_name,
                description = excluded.description,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(&localization.id)
        .bind(&context.tenant_id)
        .bind(editorial_organization_scope(context))
        .bind(localization.collection_id.as_str())
        .bind(&localization.locale)
        .bind(&localization.display_name)
        .bind(&localization.description)
        .bind(localization.created_at)
        .bind(localization.updated_at)
        .execute_unified(&self.db)
        .await
        .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn delete_collection_items(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(
                r#"
            DELETE FROM appstore_catalog_collection_item
            WHERE collection_id = ? AND tenant_id = ? AND organization_id = ?
            "#,
            )
            .bind(collection_id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn replace_collection_items(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
        items: &[CatalogCollectionItem],
    ) -> Result<(), AppstoreServiceError> {
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        self.db
            .query(
                r#"
            DELETE FROM appstore_catalog_collection_item
            WHERE collection_id = ? AND tenant_id = ? AND organization_id = ?
            "#,
            )
            .bind(collection_id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .execute_tx(&mut tx)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        for item in items {
            let highlight_json = map_collection_item_domain_to_row(item);
            self.db
                .query(
                    r#"
                INSERT INTO appstore_catalog_collection_item (
                    id, tenant_id, organization_id, collection_id, listing_id, sort_order,
                    highlight_json, starts_at, ends_at, created_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                "#,
                )
                .bind(&item.id)
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(item.collection_id.as_str())
                .bind(&item.listing_id)
                .bind(item.sort_order)
                .bind(&highlight_json)
                .bind(item.starts_at)
                .bind(item.ends_at)
                .bind(item.created_at)
                .execute_tx(&mut tx)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        }

        tx.commit()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn insert_collection_item(
        &self,
        context: &AppstoreRequestContext,
        item: &CatalogCollectionItem,
    ) -> Result<(), AppstoreServiceError> {
        let highlight_json = map_collection_item_domain_to_row(item);

        self.db
            .query(
                r#"
            INSERT INTO appstore_catalog_collection_item (
                id, tenant_id, organization_id, collection_id, listing_id, sort_order,
                highlight_json, starts_at, ends_at, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#,
            )
            .bind(&item.id)
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .bind(item.collection_id.as_str())
            .bind(&item.listing_id)
            .bind(item.sort_order)
            .bind(&highlight_json)
            .bind(item.starts_at)
            .bind(item.ends_at)
            .bind(item.created_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_featured_slots(
        &self,
        context: &AppstoreRequestContext,
    ) -> Result<Vec<CatalogFeaturedSlot>, AppstoreServiceError> {
        let rows = self
            .db
            .query_as::<CatalogFeaturedSlotRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_featured_slot
            WHERE tenant_id = ? AND organization_id = ? AND slot_status = 'active'
            ORDER BY starts_at DESC, id DESC
            "#,
                columns_csv(APPSTORE_CATALOG_FEATURED_SLOT_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_featured_slot_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_featured_slot_by_code(
        &self,
        context: &AppstoreRequestContext,
        slot_code: &str,
    ) -> Result<Option<CatalogFeaturedSlot>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CatalogFeaturedSlotRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_featured_slot
            WHERE slot_code = ? AND tenant_id = ? AND organization_id = ? AND slot_status = 'active'
            ORDER BY starts_at DESC
            LIMIT 1
            "#,
                columns_csv(APPSTORE_CATALOG_FEATURED_SLOT_COLUMNS)
            ))
            .bind(slot_code)
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_featured_slot_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn upsert_featured_slot(
        &self,
        context: &AppstoreRequestContext,
        slot: &CatalogFeaturedSlot,
    ) -> Result<(), AppstoreServiceError> {
        let (slot_status, audience_scope, platform_scope, region_scope_json) =
            map_featured_slot_domain_to_row(slot);

        self.db
            .query(
                r#"
            INSERT INTO appstore_catalog_featured_slot (
                id, tenant_id, organization_id, slot_code, listing_id, slot_status, audience_scope,
                platform_scope, region_scope_json, starts_at, ends_at, created_at, updated_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (tenant_id, organization_id, slot_code, starts_at) DO UPDATE SET
                listing_id = excluded.listing_id,
                slot_status = excluded.slot_status,
                audience_scope = excluded.audience_scope,
                platform_scope = excluded.platform_scope,
                region_scope_json = excluded.region_scope_json,
                ends_at = excluded.ends_at,
                updated_at = excluded.updated_at
            "#,
            )
            .bind(slot.id.as_str())
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .bind(&slot.slot_code)
            .bind(&slot.listing_id)
            .bind(&slot_status)
            .bind(&audience_scope)
            .bind(&platform_scope)
            .bind(&region_scope_json)
            .bind(slot.starts_at)
            .bind(slot.ends_at)
            .bind(slot.created_at)
            .bind(slot.updated_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_chart_snapshot(
        &self,
        context: &AppstoreRequestContext,
        chart_code: &str,
        snapshot_date: &str,
        locale: &str,
        platform_scope: &str,
    ) -> Result<Option<CatalogChartSnapshot>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CatalogChartSnapshotRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_chart_snapshot
            WHERE chart_code = ? AND snapshot_date = ? AND locale = ? AND platform_scope = ?
                  AND tenant_id = ?
            "#,
                columns_csv(APPSTORE_CATALOG_CHART_SNAPSHOT_COLUMNS)
            ))
            .bind(chart_code)
            .bind(snapshot_date)
            .bind(locale)
            .bind(platform_scope)
            .bind(&context.tenant_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_chart_snapshot_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_latest_chart_snapshot(
        &self,
        context: &AppstoreRequestContext,
        chart_code: &str,
        locale: &str,
        platform_scope: &str,
    ) -> Result<Option<CatalogChartSnapshot>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<CatalogChartSnapshotRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_chart_snapshot
            WHERE chart_code = ? AND locale = ? AND platform_scope = ? AND tenant_id = ?
            ORDER BY snapshot_date DESC
            LIMIT 1
            "#,
                columns_csv(APPSTORE_CATALOG_CHART_SNAPSHOT_COLUMNS)
            ))
            .bind(chart_code)
            .bind(locale)
            .bind(platform_scope)
            .bind(&context.tenant_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        row.map(map_chart_snapshot_row_to_domain)
            .transpose()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn search_listings(
        &self,
        context: &AppstoreRequestContext,
        query: Option<&str>,
        category_id: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
        listing_ids: Option<&[String]>,
    ) -> Result<Vec<ListingSummary>, AppstoreServiceError> {
        let role_restricted = listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)?;
        let mut sql = String::from(
            r#"
            SELECT l.id, l.app_id, l.app_key, COALESCE(ll.display_name,
                       (SELECT lld.display_name FROM appstore_application_listing_localization lld
                        WHERE lld.listing_id = l.id AND lld.tenant_id = l.tenant_id
                        ORDER BY lld.id ASC LIMIT 1),
                       l.app_key) AS display_name, ll.subtitle,
                   l.listing_slug, l.pricing_model,
                   (SELECT m.media_resource_id FROM appstore_application_listing_media m
                    WHERE m.listing_id = l.id AND m.media_role = 'ICON' AND m.tenant_id = l.tenant_id
                    ORDER BY m.sort_order ASC, m.id ASC LIMIT 1) AS icon_media_resource_id,
                   p.display_name AS developer_name,
                   COALESCE(ll.full_description, ll.short_description) AS description,
                   r.version_name AS current_version,
                   (SELECT art.file_size_bytes FROM appstore_application_release_artifact art
                    WHERE art.release_id = r.id AND art.artifact_status = 'verified'
                    ORDER BY art.id ASC LIMIT 1) AS file_size_bytes,
                   ll.whats_new_summary AS whats_new_summary,
                   r.published_at AS released_at,
                   l.average_rating, l.rating_count,
                   CAST(a.platforms AS TEXT) AS app_platforms,
                   a.app_type AS app_type,
                   a.access_url AS access_url
            FROM appstore_application_listing l
            LEFT JOIN appstore_application_listing_localization ll
                ON ll.listing_id = l.id AND ll.locale = l.default_locale AND ll.tenant_id = l.tenant_id
            LEFT JOIN appstore_publisher p
                ON p.id = l.publisher_id AND p.tenant_id = l.tenant_id
            LEFT JOIN appstore_application_release r
                ON r.id = l.current_release_id
            LEFT JOIN appstore_application a
                ON a.id = l.app_id AND a.tenant_id = l.tenant_id
            WHERE l.tenant_id = ?
              AND l.listing_status = 'active'
              AND l.storefront_visibility = 'visible'
              AND l.deleted_at IS NULL
            "#,
        );

        if query.is_some() {
            sql.push_str(
                "  AND (ll.display_name LIKE ? ESCAPE '\\' OR ll.subtitle LIKE ? ESCAPE '\\')\n",
            );
        }
        if category_id.is_some() {
            sql.push_str("  AND l.primary_category_id = ?\n");
        }
        if let Some(ids) = listing_ids {
            if ids.is_empty() {
                return Ok(Vec::new());
            }
            let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
            sql.push_str(&format!("  AND l.id IN ({placeholders})\n"));
        }
        if cursor.is_some() {
            // The service hands back `ListingSummary.id` as the cursor.
            sql.push_str("  AND l.id > ?\n");
        }
        if role_restricted {
            sql.push_str("  AND ");
            sql.push_str(&listing_role_predicate(&self.db, "l"));
            sql.push('\n');
        }
        // Stable sort aligned with the keyset cursor: featured/rating ordering
        // is provided by the search federation (Phase 2); the SQL fallback
        // stays deterministic so cursor pages never skip or repeat rows.
        sql.push_str("ORDER BY l.id ASC\n");
        sql.push_str("LIMIT ?\n");

        let __adapted_sql = self.db.adapt_sql(&sql);
        let mut q = self
            .db
            .query_as::<ListingSearchRow>(&__adapted_sql)
            .bind(&context.tenant_id);

        if let Some(qs) = query {
            let pattern = format!("%{}%", escape_like(qs));
            q = q.bind(pattern.clone()).bind(pattern);
        }
        if let Some(cid) = category_id {
            q = q.bind(cid);
        }
        if let Some(ids) = listing_ids {
            for listing_id in ids {
                q = q.bind(listing_id);
            }
        }
        if let Some(cursor_no) = cursor {
            q = q.bind(cursor_no);
        }
        if role_restricted {
            q = q.bind(viewer_roles_json(&context.role_codes));
        }
        q = q.bind(limit);

        let rows = q
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        let summaries = rows
            .into_iter()
            .map(map_listing_search_row_to_domain)
            .collect();
        self.attach_platform_links(context, summaries).await
    }

    async fn find_metric_snapshots(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> Result<Vec<ListingMetricSnapshot>, AppstoreServiceError> {
        let mut sql = format!(
            r#"
            SELECT {}
            FROM appstore_application_listing_metric_snapshot m
            WHERE m.listing_id = ? AND m.tenant_id = ?
              AND EXISTS (
                SELECT 1 FROM appstore_application_listing l
                WHERE l.id = m.listing_id AND l.tenant_id = m.tenant_id
                  AND l.organization_id = ? AND l.deleted_at IS NULL
              )
            "#,
            columns_csv(APPSTORE_LISTING_METRIC_SNAPSHOT_COLUMNS)
        );

        if start_date.is_some() {
            sql.push_str("  AND snapshot_date >= ?\n");
        }
        if end_date.is_some() {
            sql.push_str("  AND snapshot_date <= ?\n");
        }
        sql.push_str("ORDER BY snapshot_date ASC\n");

        let mut q = self
            .db
            .query_as::<ListingMetricSnapshotRow>(&self.db.adapt_sql(&sql))
            .bind(listing_id)
            .bind(&context.tenant_id)
            .bind(&context.organization_id);

        if let Some(sd) = start_date {
            q = q.bind(sd);
        }
        if let Some(ed) = end_date {
            q = q.bind(ed);
        }

        let rows = q
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_metric_snapshot_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_listings_by_ids(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: &[String],
        locale: Option<&str>,
    ) -> Result<Vec<ListingSummary>, AppstoreServiceError> {
        if listing_ids.is_empty() {
            return Ok(Vec::new());
        }
        let role_restricted = listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)?;

        let locale_filter = locale.unwrap_or("en-US");
        let placeholders = listing_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            r#"
            SELECT l.id, l.app_id, l.app_key, COALESCE(ll.display_name,
                       (SELECT lld.display_name FROM appstore_application_listing_localization lld
                        WHERE lld.listing_id = l.id AND lld.tenant_id = l.tenant_id
                        ORDER BY lld.id ASC LIMIT 1),
                       l.app_key) AS display_name, ll.subtitle,
                   l.listing_slug, l.pricing_model,
                   (SELECT m.media_resource_id FROM appstore_application_listing_media m
                    WHERE m.listing_id = l.id AND m.media_role = 'ICON' AND m.tenant_id = l.tenant_id
                    ORDER BY m.sort_order ASC, m.id ASC LIMIT 1) AS icon_media_resource_id,
                   p.display_name AS developer_name,
                   COALESCE(ll.full_description, ll.short_description) AS description,
                   r.version_name AS current_version,
                   (SELECT art.file_size_bytes FROM appstore_application_release_artifact art
                    WHERE art.release_id = r.id AND art.artifact_status = 'verified'
                    ORDER BY art.id ASC LIMIT 1) AS file_size_bytes,
                   ll.whats_new_summary AS whats_new_summary,
                   r.published_at AS released_at,
                   l.average_rating, l.rating_count,
                   CAST(a.platforms AS TEXT) AS app_platforms,
                   a.app_type AS app_type,
                   a.access_url AS access_url
            FROM appstore_application_listing l
            LEFT JOIN appstore_application_listing_localization ll
                ON ll.listing_id = l.id
               AND ll.locale = ?
               AND ll.tenant_id = l.tenant_id
            LEFT JOIN appstore_publisher p
                ON p.id = l.publisher_id AND p.tenant_id = l.tenant_id
            LEFT JOIN appstore_application_release r
                ON r.id = l.current_release_id
            LEFT JOIN appstore_application a
                ON a.id = l.app_id AND a.tenant_id = l.tenant_id
            WHERE l.tenant_id = ?
              AND l.id IN ({placeholders})
              AND l.listing_status = 'active'
              AND l.storefront_visibility = 'visible'
              AND l.deleted_at IS NULL
            "#,
        );
        let role_predicate = if role_restricted {
            format!(
                " AND {}\n            ",
                listing_role_predicate(&self.db, "l")
            )
        } else {
            String::new()
        };
        let sql = format!("{sql}{role_predicate}");

        let mut query = self
            .db
            .query_as::<ListingSearchRow>(&self.db.adapt_sql(&sql))
            .bind(locale_filter)
            .bind(&context.tenant_id);
        for listing_id in listing_ids {
            query = query.bind(listing_id);
        }
        if role_restricted {
            query = query.bind(viewer_roles_json(&context.role_codes));
        }

        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        let summaries = rows
            .into_iter()
            .map(map_listing_search_row_to_domain)
            .collect();
        self.attach_platform_links(context, summaries).await
    }

    async fn find_recently_updated_listings(
        &self,
        context: &AppstoreRequestContext,
        locale: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<ListingSummary>, AppstoreServiceError> {
        let role_restricted = listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)?;
        let locale_filter = locale.unwrap_or("en-US");
        let mut sql = String::from(
            r#"
            SELECT l.id, l.app_id, l.app_key, COALESCE(ll.display_name,
                       (SELECT lld.display_name FROM appstore_application_listing_localization lld
                        WHERE lld.listing_id = l.id AND lld.tenant_id = l.tenant_id
                        ORDER BY lld.id ASC LIMIT 1),
                       l.app_key) AS display_name, ll.subtitle,
                   l.listing_slug, l.pricing_model,
                   (SELECT m.media_resource_id FROM appstore_application_listing_media m
                    WHERE m.listing_id = l.id AND m.media_role = 'ICON' AND m.tenant_id = l.tenant_id
                    ORDER BY m.sort_order ASC, m.id ASC LIMIT 1) AS icon_media_resource_id,
                   p.display_name AS developer_name,
                   COALESCE(ll.full_description, ll.short_description) AS description,
                   r.version_name AS current_version,
                   (SELECT art.file_size_bytes FROM appstore_application_release_artifact art
                    WHERE art.release_id = r.id AND art.artifact_status = 'verified'
                    ORDER BY art.id ASC LIMIT 1) AS file_size_bytes,
                   ll.whats_new_summary AS whats_new_summary,
                   r.published_at AS released_at,
                   l.average_rating, l.rating_count,
                   CAST(a.platforms AS TEXT) AS app_platforms,
                   a.app_type AS app_type,
                   a.access_url AS access_url
            FROM appstore_application_listing l
            LEFT JOIN appstore_application_listing_localization ll
                ON ll.listing_id = l.id
               AND ll.locale = ?
               AND ll.tenant_id = l.tenant_id
            LEFT JOIN appstore_publisher p
                ON p.id = l.publisher_id AND p.tenant_id = l.tenant_id
            LEFT JOIN appstore_application_release r
                ON r.id = l.current_release_id
            LEFT JOIN appstore_application a
                ON a.id = l.app_id AND a.tenant_id = l.tenant_id
            WHERE l.tenant_id = ?
              AND l.listing_status = 'active'
              AND l.storefront_visibility = 'visible'
              AND l.deleted_at IS NULL
            "#,
        );

        if cursor.is_some() {
            sql.push_str(
                r#"
              AND (
                l.updated_at < (SELECT updated_at FROM appstore_application_listing WHERE id = ? AND tenant_id = ?)
                OR (
                  l.updated_at = (SELECT updated_at FROM appstore_application_listing WHERE id = ? AND tenant_id = ?)
                  AND l.id < ?
                )
              )
            "#,
            );
        }
        if role_restricted {
            sql.push_str("  AND ");
            sql.push_str(&listing_role_predicate(&self.db, "l"));
            sql.push('\n');
        }
        sql.push_str("ORDER BY l.updated_at DESC, l.id DESC\nLIMIT ?\n");

        let mut query = self
            .db
            .query_as::<ListingSearchRow>(&self.db.adapt_sql(&sql))
            .bind(locale_filter)
            .bind(&context.tenant_id);
        if let Some(cursor_id) = cursor {
            query = query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id);
        }
        if role_restricted {
            query = query.bind(viewer_roles_json(&context.role_codes));
        }
        query = query.bind(limit);

        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        let summaries = rows
            .into_iter()
            .map(map_listing_search_row_to_domain)
            .collect();
        self.attach_platform_links(context, summaries).await
    }

    async fn find_event_collections(
        &self,
        context: &AppstoreRequestContext,
        status: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<CatalogCollection>, AppstoreServiceError> {
        let now = chrono::Utc::now();
        let mut sql = format!(
            r#"
            SELECT {}
            FROM appstore_catalog_collection
            WHERE tenant_id = ? AND organization_id = ?
              AND collection_status = 'published'
              AND starts_at IS NOT NULL
              AND ends_at IS NOT NULL
            "#,
            columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
        );

        if let Some(status_filter) = status {
            match status_filter {
                "upcoming" => sql.push_str("  AND starts_at > ?\n"),
                "active" => sql.push_str("  AND starts_at <= ? AND ends_at >= ?\n"),
                "ended" => sql.push_str("  AND ends_at < ?\n"),
                _ => {}
            }
        }
        if cursor.is_some() {
            sql.push_str(
                r#"
              AND (
                starts_at < (SELECT starts_at FROM appstore_catalog_collection WHERE id = ? AND tenant_id = ? AND organization_id = ?)
                OR (
                  starts_at = (SELECT starts_at FROM appstore_catalog_collection WHERE id = ? AND tenant_id = ? AND organization_id = ?)
                  AND id < ?
                )
              )
            "#,
            );
        }
        sql.push_str("ORDER BY starts_at DESC, id DESC\nLIMIT ?\n");

        let mut query = self
            .db
            .query_as::<CatalogCollectionRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context));
        if let Some(status_filter) = status {
            match status_filter {
                "upcoming" => query = query.bind(now),
                "active" => query = query.bind(now).bind(now),
                "ended" => query = query.bind(now),
                _ => {}
            }
        }
        if let Some(cursor_id) = cursor {
            query = query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(editorial_organization_scope(context))
                .bind(cursor_id);
        }
        query = query.bind(limit);

        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        rows.into_iter()
            .map(map_collection_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_listing_name_suggestions(
        &self,
        context: &AppstoreRequestContext,
        prefix: &str,
        locale: Option<&str>,
        limit: i32,
    ) -> Result<Vec<SearchSuggestion>, AppstoreServiceError> {
        let role_restricted = listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)?;
        let locale_filter = locale.unwrap_or("en-US");
        let pattern = format!("{}%", escape_like(prefix));

        let mut sql = String::from(
            r#"
            SELECT l.id AS listing_id, ll.display_name
            FROM appstore_application_listing l
            INNER JOIN appstore_application_listing_localization ll
                ON ll.listing_id = l.id
               AND ll.locale = ?
               AND ll.tenant_id = l.tenant_id
            WHERE l.tenant_id = ?
              AND l.listing_status = 'active'
              AND l.storefront_visibility = 'visible'
              AND l.deleted_at IS NULL
              AND ll.display_name LIKE ? ESCAPE '\'
            "#,
        );
        if role_restricted {
            sql.push_str(" AND ");
            sql.push_str(&listing_role_predicate(&self.db, "l"));
            sql.push('\n');
        }
        sql.push_str("ORDER BY l.featured_score DESC, ll.display_name ASC\nLIMIT ?\n");
        let mut query = self
            .db
            .query_as::<ListingSuggestionRow>(&self.db.adapt_sql(&sql))
            .bind(locale_filter)
            .bind(&context.tenant_id)
            .bind(pattern);
        if role_restricted {
            query = query.bind(viewer_roles_json(&context.role_codes));
        }
        let rows = query
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(rows
            .into_iter()
            .map(|row| SearchSuggestion {
                text: row.display_name,
                suggestion_type: "listing".to_string(),
                listing_id: Some(row.listing_id),
            })
            .collect())
    }

    async fn find_trending_term_suggestions(
        &self,
        context: &AppstoreRequestContext,
        prefix: &str,
        locale: Option<&str>,
        limit: i32,
    ) -> Result<Vec<SearchSuggestion>, AppstoreServiceError> {
        let locale_filter = locale.unwrap_or("en-US");
        let pattern = format!("{}%", escape_like(prefix));

        let rows = self
            .db
            .query_as::<CatalogTrendingTermRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_trending_term
            WHERE tenant_id = ?
              AND locale = ?
              AND snapshot_date = (
                SELECT MAX(snapshot_date)
                FROM appstore_catalog_trending_term
                WHERE tenant_id = ? AND locale = ?
              )
              AND term LIKE ? ESCAPE '\'
            ORDER BY rank ASC
            LIMIT ?
            "#,
                columns_csv(APPSTORE_CATALOG_TRENDING_TERM_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(locale_filter)
            .bind(&context.tenant_id)
            .bind(locale_filter)
            .bind(pattern)
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(rows
            .into_iter()
            .map(|row| SearchSuggestion {
                text: row.term,
                suggestion_type: "trending".to_string(),
                listing_id: None,
            })
            .collect())
    }

    async fn find_trending_terms(
        &self,
        context: &AppstoreRequestContext,
        locale: Option<&str>,
        limit: i32,
    ) -> Result<Vec<TrendingTerm>, AppstoreServiceError> {
        let locale_filter = locale.unwrap_or("en-US");

        let rows = self
            .db
            .query_as::<CatalogTrendingTermRow>(&format!(
                r#"
            SELECT {}
            FROM appstore_catalog_trending_term
            WHERE tenant_id = ?
              AND locale = ?
              AND snapshot_date = (
                SELECT MAX(snapshot_date)
                FROM appstore_catalog_trending_term
                WHERE tenant_id = ? AND locale = ?
              )
            ORDER BY rank ASC
            LIMIT ?
            "#,
                columns_csv(APPSTORE_CATALOG_TRENDING_TERM_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(locale_filter)
            .bind(&context.tenant_id)
            .bind(locale_filter)
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(rows
            .into_iter()
            .map(map_trending_term_row_to_domain)
            .collect())
    }

    async fn find_search_history(
        &self,
        context: &AppstoreRequestContext,
        user_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<SearchHistoryEntry>, AppstoreServiceError> {
        let rows = if let Some(cursor_id) = cursor {
            self.db.query_as::< CatalogSearchHistoryRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_catalog_search_history
                WHERE tenant_id = ? AND user_id = ?
                  AND (
                    created_at < (SELECT created_at FROM appstore_catalog_search_history WHERE id = ? AND tenant_id = ? AND user_id = ?)
                    OR (
                      created_at = (SELECT created_at FROM appstore_catalog_search_history WHERE id = ? AND tenant_id = ? AND user_id = ?)
                      AND id < ?
                    )
                  )
                ORDER BY created_at DESC, id DESC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATALOG_SEARCH_HISTORY_COLUMNS)
            ))
            .bind(&context.tenant_id)
            .bind(user_id)
            .bind(cursor_id)
            .bind(&context.tenant_id)
            .bind(user_id)
            .bind(cursor_id)
            .bind(&context.tenant_id)
            .bind(user_id)
            .bind(cursor_id)
            .bind(limit)
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            self.db
                .query_as::<CatalogSearchHistoryRow>(&format!(
                    r#"
                SELECT {}
                FROM appstore_catalog_search_history
                WHERE tenant_id = ? AND user_id = ?
                ORDER BY created_at DESC, id DESC
                LIMIT ?
                "#,
                    columns_csv(APPSTORE_CATALOG_SEARCH_HISTORY_COLUMNS)
                ))
                .bind(&context.tenant_id)
                .bind(user_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };

        Ok(rows
            .into_iter()
            .map(map_search_history_row_to_domain)
            .collect())
    }

    async fn insert_search_history(
        &self,
        context: &AppstoreRequestContext,
        entry: &SearchHistoryEntry,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(
                r#"
            INSERT INTO appstore_catalog_search_history (
                id, tenant_id, user_id, query_text, filters_json, result_count, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?)
            "#,
            )
            .bind(&entry.id)
            .bind(&context.tenant_id)
            .bind(&entry.user_id)
            .bind(&entry.query_text)
            .bind(&entry.filters_json)
            .bind(entry.result_count)
            .bind(entry.created_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn clear_search_history(
        &self,
        context: &AppstoreRequestContext,
        user_id: &str,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(
                r#"
            DELETE FROM appstore_catalog_search_history
            WHERE tenant_id = ? AND user_id = ?
            "#,
            )
            .bind(&context.tenant_id)
            .bind(user_id)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(())
    }

    async fn find_publisher_id_by_owner(
        &self,
        context: &AppstoreRequestContext,
        owner_user_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT id FROM appstore_publisher
               WHERE tenant_id = ? AND organization_id = ? AND owner_user_id = ? AND deleted_at IS NULL
               LIMIT 1"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(owner_user_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(row.map(|(id,)| id))
    }

    async fn find_publisher_id_by_member(
        &self,
        context: &AppstoreRequestContext,
        user_id: &str,
    ) -> Result<Option<String>, AppstoreServiceError> {
        let row: Option<(String,)> = self
            .db
            .query_as::<(String,)>(
                r#"SELECT p.id FROM appstore_publisher p
               JOIN appstore_publisher_member m
                 ON m.publisher_id = p.id AND m.tenant_id = p.tenant_id
                    AND m.organization_id = p.organization_id
               WHERE p.tenant_id = ? AND p.organization_id = ? AND p.deleted_at IS NULL
                 AND m.organization_id = ? AND m.user_id = ?
                 AND m.member_status = 'active'
               LIMIT 1"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .bind(&context.organization_id)
            .bind(user_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(row.map(|(id,)| id))
    }

    async fn aggregate_publisher_metrics(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        date_from: Option<&str>,
        date_to: Option<&str>,
    ) -> Result<PublisherAnalyticsOverview, AppstoreServiceError> {
        let mut sql = String::from(
            r#"
            SELECT
              COUNT(DISTINCT l.id) AS listing_count,
              COALESCE(SUM(m.impression_count), 0)::bigint AS total_impressions,
              COALESCE(SUM(m.detail_view_count), 0)::bigint AS total_detail_views,
              COALESCE(SUM(m.install_count), 0)::bigint AS total_installs,
              COALESCE(SUM(m.uninstall_count), 0)::bigint AS total_uninstalls,
              COALESCE(SUM(m.update_count), 0)::bigint AS total_updates
            FROM appstore_application_listing l
            LEFT JOIN appstore_application_listing_metric_snapshot m
              ON m.listing_id = l.id AND m.tenant_id = l.tenant_id
            WHERE l.tenant_id = ? AND l.publisher_id = ? AND l.deleted_at IS NULL
            "#,
        );

        if date_from.is_some() {
            sql.push_str(" AND (m.snapshot_date IS NULL OR m.snapshot_date >= ?)\n");
        }
        if date_to.is_some() {
            sql.push_str(" AND (m.snapshot_date IS NULL OR m.snapshot_date <= ?)\n");
        }

        let mut q = self
            .db
            .query_as::<(i64, i64, i64, i64, i64, i64)>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id)
            .bind(publisher_id);

        if let Some(from) = date_from {
            q = q.bind(from);
        }
        if let Some(to) = date_to {
            q = q.bind(to);
        }

        let (
            listing_count,
            total_impressions,
            total_detail_views,
            total_installs,
            total_uninstalls,
            total_updates,
        ) = q
            .fetch_one(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(PublisherAnalyticsOverview {
            publisher_id: publisher_id.to_string(),
            listing_count: listing_count as i32,
            total_impressions,
            total_detail_views,
            total_installs,
            total_uninstalls,
            total_updates,
        })
    }

    async fn list_publisher_listing_metrics(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        date_from: Option<&str>,
        date_to: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<PublisherListingMetricsSummary>, AppstoreServiceError> {
        let mut sql = String::from(
            r#"
            SELECT
              l.id,
              l.listing_slug,
              ll.display_name,
              CAST(COALESCE(SUM(m.impression_count), 0) AS BIGINT) AS impression_count,
              CAST(COALESCE(SUM(m.detail_view_count), 0) AS BIGINT) AS detail_view_count,
              CAST(COALESCE(SUM(m.install_count), 0) AS BIGINT) AS install_count,
              CAST(COALESCE(SUM(m.uninstall_count), 0) AS BIGINT) AS uninstall_count,
              CAST(COALESCE(SUM(m.update_count), 0) AS BIGINT) AS update_count
            FROM appstore_application_listing l
            LEFT JOIN appstore_application_listing_localization ll
              ON ll.listing_id = l.id AND ll.locale = l.default_locale AND ll.tenant_id = l.tenant_id
            LEFT JOIN appstore_application_listing_metric_snapshot m
              ON m.listing_id = l.id AND m.tenant_id = l.tenant_id
            WHERE l.tenant_id = ? AND l.organization_id = ? AND l.publisher_id = ? AND l.deleted_at IS NULL
            "#,
        );

        if date_from.is_some() {
            sql.push_str(" AND (m.snapshot_date IS NULL OR m.snapshot_date >= ?)\n");
        }
        if date_to.is_some() {
            sql.push_str(" AND (m.snapshot_date IS NULL OR m.snapshot_date <= ?)\n");
        }
        if cursor.is_some() {
            // Newest first on (created_at, id), matching the other admin list
            // keysets: resolve the cursor listing's ordering tuple in SQL.
            sql.push_str(
                " AND (l.created_at < (SELECT c.created_at FROM appstore_application_listing c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) OR (l.created_at = (SELECT c.created_at FROM appstore_application_listing c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = ?) AND l.id < ?))\n",
            );
        }
        sql.push_str(
            "GROUP BY l.id, l.listing_slug, ll.display_name, l.created_at\nORDER BY l.created_at DESC, l.id DESC\nLIMIT ?\n",
        );

        let mut q = self
            .db
            .query_as::<(String, String, Option<String>, i64, i64, i64, i64, i64)>(
                &self.db.adapt_sql(&sql),
            )
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .bind(publisher_id);

        if let Some(from) = date_from {
            q = q.bind(from);
        }
        if let Some(to) = date_to {
            q = q.bind(to);
        }
        if let Some(cursor_id) = cursor {
            let organization_id = editorial_organization_scope(context);
            q = q
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(organization_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(organization_id)
                .bind(cursor_id);
        }
        q = q.bind(limit);

        let rows = q
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(rows
            .into_iter()
            .map(
                |(
                    listing_id,
                    listing_slug,
                    display_name,
                    impression_count,
                    detail_view_count,
                    install_count,
                    uninstall_count,
                    update_count,
                )| PublisherListingMetricsSummary {
                    listing_id,
                    listing_slug,
                    display_name,
                    impression_count,
                    detail_view_count,
                    install_count,
                    uninstall_count,
                    update_count,
                },
            )
            .collect())
    }

    async fn listing_belongs_to_publisher(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        publisher_id: &str,
    ) -> Result<bool, AppstoreServiceError> {
        let row: Option<(i64,)> = self
            .db
            .query_as::<(i64,)>(
                r#"SELECT COUNT(*) FROM appstore_application_listing
               WHERE tenant_id = ? AND id = ? AND publisher_id = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(listing_id)
            .bind(publisher_id)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(row.map(|(count,)| count > 0).unwrap_or(false))
    }

    async fn count_operator_dashboard_stats(
        &self,
        context: &AppstoreRequestContext,
    ) -> Result<OperatorDashboardStats, AppstoreServiceError> {
        let listing_count: (i64,) = self
            .db
            .query_as::<(i64,)>(
                r#"SELECT COUNT(*) FROM appstore_application_listing
               WHERE tenant_id = ? AND organization_id = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .fetch_one(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let publisher_count: (i64,) = self
            .db
            .query_as::<(i64,)>(
                r#"SELECT COUNT(*) FROM appstore_publisher
               WHERE tenant_id = ? AND organization_id = ? AND deleted_at IS NULL"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .fetch_one(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let pending_review_count: (i64,) = self
            .db
            .query_as::<(i64,)>(
                r#"SELECT COUNT(*) FROM appstore_moderation_review
               WHERE tenant_id = ? AND organization_id = ?
                 AND review_status IN ('pending', 'in_review')"#,
            )
            .bind(&context.tenant_id)
            .bind(&context.organization_id)
            .fetch_one(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        Ok(OperatorDashboardStats {
            listing_count: listing_count.0 as i32,
            publisher_count: publisher_count.0 as i32,
            pending_review_count: pending_review_count.0 as i32,
        })
    }

    async fn find_operator_search_analytics(
        &self,
        context: &AppstoreRequestContext,
        query: Option<&str>,
        date_from: Option<&str>,
        date_to: Option<&str>,
        limit: i32,
    ) -> Result<OperatorSearchAnalytics, AppstoreServiceError> {
        let mut sql = format!(
            r#"
            SELECT {}
            FROM appstore_catalog_search_history
            WHERE tenant_id = ?
            "#,
            columns_csv(APPSTORE_CATALOG_SEARCH_HISTORY_COLUMNS)
        );

        if query.is_some() {
            sql.push_str(" AND query_text LIKE ? ESCAPE '\\'\n");
        }
        if date_from.is_some() {
            sql.push_str(" AND created_at >= ?\n");
        }
        if date_to.is_some() {
            sql.push_str(" AND created_at <= ?\n");
        }
        sql.push_str("ORDER BY created_at DESC, id DESC\nLIMIT ?\n");

        let mut q = self
            .db
            .query_as::<CatalogSearchHistoryRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id);

        if let Some(qs) = query {
            let pattern = format!("%{}%", escape_like(qs));
            q = q.bind(pattern);
        }
        if let Some(from) = date_from {
            q = q.bind(from);
        }
        if let Some(to) = date_to {
            q = q.bind(to);
        }
        q = q.bind(limit);

        let search_rows = q
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;

        let trending_terms = self.find_trending_terms(context, None, limit).await?;

        Ok(OperatorSearchAnalytics {
            recent_searches: search_rows
                .into_iter()
                .map(map_search_history_row_to_domain)
                .collect(),
            trending_terms,
        })
    }
    async fn insert_feedback(
        &self,
        context: &AppstoreRequestContext,
        feedback: &Feedback,
    ) -> Result<(), AppstoreServiceError> {
        self.db
            .query(&self.db.adapt_sql(
                r#"
                INSERT INTO appstore_feedback (
                    id, tenant_id, organization_id, user_id, feedback_type, content,
                    contact, listing_id, app_key, status, created_at, updated_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                "#,
            ))
            .bind(&feedback.id)
            .bind(&context.tenant_id)
            .bind(
                context
                    .organization_id
                    .clone()
                    .unwrap_or_else(|| "0".to_string()),
            )
            .bind(feedback.user_id.as_deref().unwrap_or(""))
            .bind(&feedback.feedback_type)
            .bind(&feedback.content)
            .bind(feedback.contact.as_deref().unwrap_or(""))
            .bind(feedback.listing_id.as_deref().unwrap_or(""))
            .bind(feedback.app_key.as_deref().unwrap_or(""))
            .bind(&feedback.status)
            .bind(feedback.created_at)
            .bind(feedback.created_at)
            .execute_unified(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(())
    }

    async fn find_expert_catalog_entries(
        &self,
        context: &AppstoreRequestContext,
        query: ExpertCatalogQuery<'_>,
    ) -> Result<Vec<ExpertCatalogEntry>, AppstoreServiceError> {
        let mut sql = String::from(
            r#"
            SELECT id, tenant_id, organization_id, expert_code, expert_name, description,
                   category_code, COALESCE(profile_json, '{}') AS profile_json,
                   expert_status, featured, sort_weight, published_at, created_at, updated_at
            FROM appstore_expert_catalog
            WHERE tenant_id = ? AND expert_status = 'published' AND deleted_at IS NULL
            "#,
        );

        if query.category_code.is_some() {
            sql.push_str("  AND category_code = ?\n");
        }

        // Keyset pagination over the exact ordering below; a malformed cursor
        // degrades to the first page instead of hiding rows.
        let cursor_key = query.cursor.and_then(parse_expert_cursor);
        if cursor_key.is_some() {
            match query.order {
                ExpertSortOrder::SortWeightAsc => {
                    sql.push_str("  AND (sort_weight > ? OR (sort_weight = ? AND id > ?))\n");
                }
                ExpertSortOrder::SortWeightDesc => {
                    sql.push_str("  AND (sort_weight < ? OR (sort_weight = ? AND id < ?))\n");
                }
            }
        }

        // `id` breaks ties so `sort_weight` alone never makes two rows
        // interchangeable across page boundaries.
        match query.order {
            ExpertSortOrder::SortWeightAsc => {
                sql.push_str("ORDER BY sort_weight ASC, id ASC\n");
            }
            ExpertSortOrder::SortWeightDesc => {
                sql.push_str("ORDER BY sort_weight DESC, id DESC\n");
            }
        }
        sql.push_str("LIMIT ?\n");

        let adapted = self.db.adapt_sql(&sql);
        let mut q = self
            .db
            .query_as::<ExpertCatalogRow>(&adapted)
            .bind(context.tenant_id.as_str());
        if let Some(category_code) = query.category_code {
            q = q.bind(category_code);
        }
        if let Some((sort_weight, last_id)) = cursor_key {
            q = q.bind(sort_weight).bind(sort_weight).bind(last_id);
        }
        q = q.bind(query.limit);

        let rows = q
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        Ok(rows
            .into_iter()
            .map(map_expert_catalog_row_to_domain)
            .collect())
    }

    async fn find_expert_catalog_entry(
        &self,
        context: &AppstoreRequestContext,
        expert_ref: &str,
    ) -> Result<Option<ExpertCatalogEntry>, AppstoreServiceError> {
        let row = self
            .db
            .query_as::<ExpertCatalogRow>(&self.db.adapt_sql(
                r#"
                SELECT id, tenant_id, organization_id, expert_code, expert_name, description,
                       category_code, COALESCE(profile_json, '{}') AS profile_json,
                       expert_status, featured, sort_weight, published_at, created_at, updated_at
                FROM appstore_expert_catalog
                WHERE tenant_id = ? AND expert_status = 'published' AND deleted_at IS NULL
                  AND (id = ? OR expert_code = ?)
                LIMIT 1
                "#,
            ))
            .bind(context.tenant_id.as_str())
            .bind(expert_ref)
            .bind(expert_ref)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;

        Ok(row.map(map_expert_catalog_row_to_domain))
    }

    async fn listing_role_policy_enabled(
        &self,
        context: &AppstoreRequestContext,
    ) -> Result<bool, AppstoreServiceError> {
        listing_role_restriction_enabled(&self.db, &context.tenant_id)
            .await
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_public_category_children(
        &self,
        context: &AppstoreRequestContext,
        parent_id: Option<&str>,
        root_only: bool,
        keyword: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<Category>, AppstoreServiceError> {
        let scope = if root_only {
            "parent_category_id IS NULL"
        } else if parent_id.is_some() {
            "parent_category_id = ?"
        } else {
            "1 = 1"
        };
        let like_pattern = keyword
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", escape_like(&value.to_lowercase())));
        let keyword_sql = if like_pattern.is_some() {
            " AND (LOWER(category_code) LIKE ? ESCAPE '\\' OR EXISTS (\
               SELECT 1 FROM appstore_category_localization cl \
               WHERE cl.tenant_id = appstore_category.tenant_id \
                 AND cl.organization_id = '0' \
                 AND cl.category_id = appstore_category.id \
                 AND LOWER(cl.display_name) LIKE ? ESCAPE '\\'))"
        } else {
            ""
        };
        let rows = if let Some(cursor_value) = cursor {
            let (cursor_sort_order, cursor_id) = parse_category_cursor(cursor_value);
            let mut query = self.db.query_as::<CategoryRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = '0'
                  AND category_status = 'active' AND {scope}{keyword_sql}
                  AND (sort_order > ? OR (sort_order = ? AND id > ?))
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATEGORY_COLUMNS)
            ));
            query = query.bind(&context.tenant_id);
            if let Some(parent_id) = parent_id {
                if !root_only {
                    query = query.bind(parent_id);
                }
            }
            if let Some(pattern) = &like_pattern {
                query = query.bind(pattern).bind(pattern);
            }
            query
                .bind(cursor_sort_order)
                .bind(cursor_sort_order)
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            let mut query = self.db.query_as::<CategoryRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_category
                WHERE tenant_id = ? AND organization_id = '0'
                  AND category_status = 'active' AND {scope}{keyword_sql}
                ORDER BY sort_order ASC, id ASC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATEGORY_COLUMNS)
            ));
            query = query.bind(&context.tenant_id);
            if let Some(parent_id) = parent_id {
                if !root_only {
                    query = query.bind(parent_id);
                }
            }
            if let Some(pattern) = &like_pattern {
                query = query.bind(pattern).bind(pattern);
            }
            query
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };
        rows.into_iter()
            .map(map_category_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_public_collections(
        &self,
        context: &AppstoreRequestContext,
        keyword: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> Result<Vec<CatalogCollection>, AppstoreServiceError> {
        let like_pattern = keyword
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", escape_like(&value.to_lowercase())));
        let keyword_sql = if like_pattern.is_some() {
            " AND (LOWER(collection_code) LIKE ? ESCAPE '\\' OR EXISTS (\
               SELECT 1 FROM appstore_catalog_collection_localization cl \
               WHERE cl.tenant_id = appstore_catalog_collection.tenant_id \
                 AND cl.organization_id = '0' \
                 AND cl.collection_id = appstore_catalog_collection.id \
                 AND LOWER(cl.display_name) LIKE ? ESCAPE '\\'))"
        } else {
            ""
        };
        let rows = if let Some(cursor_id) = cursor {
            let mut query = self.db.query_as::<CatalogCollectionRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_catalog_collection
                WHERE tenant_id = ? AND organization_id = '0' AND collection_status != 'archived'
                  {keyword_sql}
                  AND (
                    created_at < (SELECT c.created_at FROM appstore_catalog_collection c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = '0')
                    OR (created_at = (SELECT c.created_at FROM appstore_catalog_collection c WHERE c.id = ? AND c.tenant_id = ? AND c.organization_id = '0') AND id < ?)
                  )
                ORDER BY created_at DESC, id DESC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
            ));
            query = query.bind(&context.tenant_id);
            if let Some(pattern) = &like_pattern {
                query = query.bind(pattern).bind(pattern);
            }
            query
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id)
                .bind(&context.tenant_id)
                .bind(cursor_id)
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        } else {
            let mut query = self.db.query_as::<CatalogCollectionRow>(&format!(
                r#"
                SELECT {}
                FROM appstore_catalog_collection
                WHERE tenant_id = ? AND organization_id = '0' AND collection_status != 'archived'
                  {keyword_sql}
                ORDER BY created_at DESC, id DESC
                LIMIT ?
                "#,
                columns_csv(APPSTORE_CATALOG_COLLECTION_COLUMNS)
            ));
            query = query.bind(&context.tenant_id);
            if let Some(pattern) = &like_pattern {
                query = query.bind(pattern).bind(pattern);
            }
            query
                .bind(limit)
                .fetch_all(&self.db)
                .await
                .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?
        };
        rows.into_iter()
            .map(map_collection_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn find_public_featured_slots(
        &self,
        context: &AppstoreRequestContext,
        keyword: Option<&str>,
    ) -> Result<Vec<CatalogFeaturedSlot>, AppstoreServiceError> {
        let like_pattern = keyword
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", escape_like(&value.to_lowercase())));
        let keyword_sql = if like_pattern.is_some() {
            " AND (LOWER(slot_code) LIKE ? ESCAPE '\\' OR LOWER(listing_id) LIKE ? ESCAPE '\\')"
        } else {
            ""
        };
        let sql = format!(
            "SELECT {} FROM appstore_catalog_featured_slot \
             WHERE tenant_id = ? AND organization_id = '0' AND slot_status = 'active'{} \
             ORDER BY starts_at DESC, id DESC",
            columns_csv(APPSTORE_CATALOG_FEATURED_SLOT_COLUMNS),
            keyword_sql
        );
        let mut query = self
            .db
            .query_as::<CatalogFeaturedSlotRow>(&self.db.adapt_sql(&sql))
            .bind(&context.tenant_id);
        if let Some(pattern) = &like_pattern {
            query = query.bind(pattern).bind(pattern);
        }
        let rows = query
            .fetch_all(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        rows.into_iter()
            .map(map_featured_slot_row_to_domain)
            .collect::<Result<Vec<_>, _>>()
            .map_err(AppstoreServiceError::Internal)
    }

    async fn featured_slot_code_exists(
        &self,
        context: &AppstoreRequestContext,
        slot_code: &str,
    ) -> Result<bool, AppstoreServiceError> {
        let row: Option<(i64,)> = self
            .db
            .query_as::<(i64,)>(
                "SELECT COUNT(*) FROM appstore_catalog_featured_slot \
                 WHERE tenant_id = ? AND organization_id = ? AND slot_code = ?",
            )
            .bind(&context.tenant_id)
            .bind(editorial_organization_scope(context))
            .bind(slot_code)
            .fetch_optional(&self.db)
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {e}")))?;
        Ok(row.map(|(count,)| count > 0).unwrap_or(false))
    }

    async fn resolve_or_clone_org_listing(
        &self,
        context: &AppstoreRequestContext,
        public_listing_id: &str,
    ) -> Result<String, AppstoreServiceError> {
        let organization_id = context.organization_id.as_deref().unwrap_or("0");
        let mut tx = self
            .db
            .begin()
            .await
            .map_err(|e| AppstoreServiceError::Internal(format!("Database error: {}", e)))?;
        let result = crate::repository::public_market::resolve_or_clone_public_listing_for_org(
            &self.db,
            &mut tx,
            &context.tenant_id,
            organization_id,
            public_listing_id,
        )
        .await
        .map_err(crate::repository::public_market::map_to_catalog_error);
        match result {
            Ok(listing_id) => {
                tx.commit().await.map_err(|e| {
                    AppstoreServiceError::Internal(format!("Database error: {}", e))
                })?;
                Ok(listing_id)
            }
            Err(error) => {
                let _ = tx.rollback().await;
                Err(error)
            }
        }
    }
}

/// Split an opaque category cursor into its `(sort_order, id)` key.
///
/// The catalog service emits `"{sort_order}:{category_id}"`. A malformed value
/// starts from the beginning instead of scanning from an arbitrary key, so an
/// invalid cursor degrades to the first page rather than hiding rows.
fn parse_category_cursor(cursor: &str) -> (i32, String) {
    match cursor.split_once(':') {
        Some((sort_order, id)) if !id.is_empty() => (
            sort_order.parse::<i32>().unwrap_or(i32::MIN),
            id.to_string(),
        ),
        _ => (i32::MIN, String::new()),
    }
}

/// Split an opaque expert cursor into its `(sort_weight, id)` keyset.
///
/// The catalog service emits `"{sort_weight}:{id}"` (see
/// `service::expert_catalog::expert_cursor`). A malformed value returns `None`
/// so the lookup starts at the first page instead of silently filtering rows
/// out from an arbitrary key.
fn parse_expert_cursor(cursor: &str) -> Option<(i32, String)> {
    match cursor.split_once(':') {
        Some((sort_weight, id)) if !id.is_empty() => {
            Some((sort_weight.parse::<i32>().ok()?, id.to_string()))
        }
        _ => None,
    }
}

#[cfg(test)]
mod expert_cursor_tests {
    use super::parse_expert_cursor;

    #[test]
    fn parses_the_service_cursor_format() {
        assert_eq!(
            parse_expert_cursor("7:531000000000000007"),
            Some((7, "531000000000000007".to_string()))
        );
        assert_eq!(
            parse_expert_cursor("-3:exp-senior-dev"),
            Some((-3, "exp-senior-dev".to_string()))
        );
    }

    #[test]
    fn rejects_malformed_cursors_so_a_page_restarts() {
        assert_eq!(parse_expert_cursor(""), None);
        assert_eq!(parse_expert_cursor("not-a-weight:531000000000000007"), None);
        assert_eq!(parse_expert_cursor("7:"), None);
        assert_eq!(parse_expert_cursor("7"), None);
    }
}
