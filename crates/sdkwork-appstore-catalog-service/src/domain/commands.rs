//! Catalog operation requests.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogOperationRequest {
    pub operation_id: &'static str,
    pub idempotency_key: Option<String>,
}

impl CatalogOperationRequest {
    pub fn new(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            idempotency_key: None,
        }
    }

    pub fn with_idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HomeRetrieveRequest {
    pub locale: Option<String>,
    pub platform: Option<String>,
}

impl HomeRetrieveRequest {
    pub fn new() -> Self {
        Self {
            locale: None,
            platform: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoriesListRequest {
    pub locale: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
    /// Case-insensitive keyword over category code and localized display name.
    pub q: Option<String>,
    /// Operator-only filter: list the direct children of this category.
    pub parent_category_id: Option<String>,
    /// Operator-only filter: list only root categories.
    pub root_only: bool,
}

impl CategoriesListRequest {
    pub fn new() -> Self {
        Self {
            locale: None,
            cursor: None,
            page_size: None,
            q: None,
            parent_category_id: None,
            root_only: false,
        }
    }

    pub fn with_q(mut self, q: impl Into<String>) -> Self {
        self.q = Some(q.into());
        self
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    pub fn with_parent_category_id(mut self, parent_category_id: impl Into<String>) -> Self {
        self.parent_category_id = Some(parent_category_id.into());
        self.root_only = false;
        self
    }

    pub fn with_root_only(mut self, root_only: bool) -> Self {
        self.root_only = root_only;
        if root_only {
            self.parent_category_id = None;
        }
        self
    }
}

/// Public-market import of one category by its public category code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicCategoryImportRequest {
    pub category_code: String,
}

impl PublicCategoryImportRequest {
    pub fn new(category_code: impl Into<String>) -> Self {
        Self {
            category_code: category_code.into(),
        }
    }
}

/// Public-market import of one editorial collection by its public code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicCollectionImportRequest {
    pub collection_code: String,
}

impl PublicCollectionImportRequest {
    pub fn new(collection_code: impl Into<String>) -> Self {
        Self {
            collection_code: collection_code.into(),
        }
    }
}

/// Public-market import of one featured slot by its public slot code.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicFeaturedSlotImportRequest {
    pub slot_code: String,
}

impl PublicFeaturedSlotImportRequest {
    pub fn new(slot_code: impl Into<String>) -> Self {
        Self {
            slot_code: slot_code.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryRetrieveRequest {
    pub category_id: String,
    pub locale: Option<String>,
}

impl CategoryRetrieveRequest {
    pub fn new(category_id: impl Into<String>) -> Self {
        Self {
            category_id: category_id.into(),
            locale: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryCreateRequest {
    /// Explicit platform code; omit (or leave blank) to auto-generate one.
    pub category_code: Option<String>,
    pub parent_category_id: Option<String>,
    pub category_level: Option<i32>,
    pub sort_order: Option<i32>,
    pub icon_media_resource_id: Option<String>,
    pub localizations: Vec<CategoryLocalizationInput>,
}

impl CategoryCreateRequest {
    pub fn new(category_code: impl Into<String>) -> Self {
        Self {
            category_code: Some(category_code.into()),
            parent_category_id: None,
            category_level: None,
            sort_order: None,
            icon_media_resource_id: None,
            localizations: Vec::new(),
        }
    }

    /// Create with a backend-generated code (from the display name).
    pub fn new_auto() -> Self {
        Self {
            category_code: None,
            parent_category_id: None,
            category_level: None,
            sort_order: None,
            icon_media_resource_id: None,
            localizations: Vec::new(),
        }
    }

    pub fn with_parent_category_id(mut self, id: impl Into<String>) -> Self {
        self.parent_category_id = Some(id.into());
        self
    }

    pub fn with_category_level(mut self, level: i32) -> Self {
        self.category_level = Some(level);
        self
    }

    pub fn with_sort_order(mut self, order: i32) -> Self {
        self.sort_order = Some(order);
        self
    }

    pub fn with_icon_media_resource_id(mut self, id: impl Into<String>) -> Self {
        self.icon_media_resource_id = Some(id.into());
        self
    }

    pub fn with_localizations(mut self, localizations: Vec<CategoryLocalizationInput>) -> Self {
        self.localizations = localizations;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct CategoryLocalizationInput {
    pub locale: String,
    pub display_name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CategoryUpdateRequest {
    pub category_id: String,
    pub parent_category_id: Option<String>,
    pub category_level: Option<i32>,
    pub sort_order: Option<i32>,
    pub icon_media_resource_id: Option<String>,
    pub status: Option<String>,
    pub localizations: Option<Vec<CategoryLocalizationInput>>,
}

impl CategoryUpdateRequest {
    pub fn new(category_id: impl Into<String>) -> Self {
        Self {
            category_id: category_id.into(),
            parent_category_id: None,
            category_level: None,
            sort_order: None,
            icon_media_resource_id: None,
            status: None,
            localizations: None,
        }
    }

    pub fn with_parent_category_id(mut self, id: impl Into<String>) -> Self {
        self.parent_category_id = Some(id.into());
        self
    }

    pub fn with_category_level(mut self, level: i32) -> Self {
        self.category_level = Some(level);
        self
    }

    pub fn with_sort_order(mut self, order: i32) -> Self {
        self.sort_order = Some(order);
        self
    }

    pub fn with_icon_media_resource_id(mut self, id: impl Into<String>) -> Self {
        self.icon_media_resource_id = Some(id.into());
        self
    }

    pub fn with_status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn with_localizations(mut self, localizations: Vec<CategoryLocalizationInput>) -> Self {
        self.localizations = Some(localizations);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionsListRequest {
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
    pub audience_scope: Option<String>,
    /// Case-insensitive keyword over collection code and localized display name.
    pub q: Option<String>,
}

impl CollectionsListRequest {
    pub fn new() -> Self {
        Self {
            cursor: None,
            page_size: None,
            audience_scope: None,
            q: None,
        }
    }

    pub fn with_q(mut self, q: impl Into<String>) -> Self {
        self.q = Some(q.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    pub fn with_audience_scope(mut self, scope: impl Into<String>) -> Self {
        self.audience_scope = Some(scope.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionRetrieveRequest {
    pub collection_id: String,
    pub locale: Option<String>,
}

impl CollectionRetrieveRequest {
    pub fn new(collection_id: impl Into<String>) -> Self {
        Self {
            collection_id: collection_id.into(),
            locale: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionCreateRequest {
    pub collection_code: String,
    pub collection_type: String,
    pub audience_scope: String,
    pub sort_order: Option<i32>,
    pub cover_media_resource_id: Option<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub localizations: Vec<CollectionLocalizationInput>,
}

impl CollectionCreateRequest {
    pub fn new(
        collection_code: impl Into<String>,
        collection_type: impl Into<String>,
        audience_scope: impl Into<String>,
    ) -> Self {
        Self {
            collection_code: collection_code.into(),
            collection_type: collection_type.into(),
            audience_scope: audience_scope.into(),
            sort_order: None,
            cover_media_resource_id: None,
            starts_at: None,
            ends_at: None,
            localizations: Vec::new(),
        }
    }

    pub fn with_sort_order(mut self, order: i32) -> Self {
        self.sort_order = Some(order);
        self
    }

    pub fn with_cover_media_resource_id(mut self, id: impl Into<String>) -> Self {
        self.cover_media_resource_id = Some(id.into());
        self
    }

    pub fn with_starts_at(mut self, starts_at: impl Into<String>) -> Self {
        self.starts_at = Some(starts_at.into());
        self
    }

    pub fn with_ends_at(mut self, ends_at: impl Into<String>) -> Self {
        self.ends_at = Some(ends_at.into());
        self
    }

    pub fn with_localizations(mut self, localizations: Vec<CollectionLocalizationInput>) -> Self {
        self.localizations = localizations;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct CollectionLocalizationInput {
    pub locale: String,
    pub display_name: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionUpdateRequest {
    pub collection_id: String,
    pub collection_type: Option<String>,
    pub audience_scope: Option<String>,
    pub sort_order: Option<i32>,
    pub cover_media_resource_id: Option<String>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
    pub status: Option<String>,
    pub localizations: Option<Vec<CollectionLocalizationInput>>,
}

impl CollectionUpdateRequest {
    pub fn new(collection_id: impl Into<String>) -> Self {
        Self {
            collection_id: collection_id.into(),
            collection_type: None,
            audience_scope: None,
            sort_order: None,
            cover_media_resource_id: None,
            starts_at: None,
            ends_at: None,
            status: None,
            localizations: None,
        }
    }

    pub fn with_collection_type(mut self, collection_type: impl Into<String>) -> Self {
        self.collection_type = Some(collection_type.into());
        self
    }

    pub fn with_audience_scope(mut self, scope: impl Into<String>) -> Self {
        self.audience_scope = Some(scope.into());
        self
    }

    pub fn with_sort_order(mut self, order: i32) -> Self {
        self.sort_order = Some(order);
        self
    }

    pub fn with_cover_media_resource_id(mut self, id: impl Into<String>) -> Self {
        self.cover_media_resource_id = Some(id.into());
        self
    }

    pub fn with_starts_at(mut self, starts_at: impl Into<String>) -> Self {
        self.starts_at = Some(starts_at.into());
        self
    }

    pub fn with_ends_at(mut self, ends_at: impl Into<String>) -> Self {
        self.ends_at = Some(ends_at.into());
        self
    }

    pub fn with_status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    pub fn with_localizations(mut self, localizations: Vec<CollectionLocalizationInput>) -> Self {
        self.localizations = Some(localizations);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct CollectionItemInput {
    pub listing_id: String,
    pub sort_order: Option<i32>,
    pub highlight: Option<serde_json::Value>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CollectionItemsUpsertRequest {
    pub collection_id: String,
    pub items: Vec<CollectionItemInput>,
}

impl CollectionItemsUpsertRequest {
    pub fn new(collection_id: impl Into<String>, items: Vec<CollectionItemInput>) -> Self {
        Self {
            collection_id: collection_id.into(),
            items,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeaturedListRequest {
    pub audience_scope: Option<String>,
    pub platform_scope: Option<String>,
    /// Case-insensitive keyword over slot code and promoted listing id.
    pub q: Option<String>,
}

impl FeaturedListRequest {
    pub fn new() -> Self {
        Self {
            audience_scope: None,
            platform_scope: None,
            q: None,
        }
    }

    pub fn with_q(mut self, q: impl Into<String>) -> Self {
        self.q = Some(q.into());
        self
    }

    pub fn with_audience_scope(mut self, scope: impl Into<String>) -> Self {
        self.audience_scope = Some(scope.into());
        self
    }

    pub fn with_platform_scope(mut self, scope: impl Into<String>) -> Self {
        self.platform_scope = Some(scope.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeaturedUpsertRequest {
    pub slot_code: String,
    pub listing_id: String,
    pub audience_scope: String,
    pub platform_scope: Option<String>,
    pub region_scope: Option<Vec<String>>,
    pub starts_at: String,
    pub ends_at: String,
}

impl FeaturedUpsertRequest {
    pub fn new(
        slot_code: impl Into<String>,
        listing_id: impl Into<String>,
        audience_scope: impl Into<String>,
        starts_at: impl Into<String>,
        ends_at: impl Into<String>,
    ) -> Self {
        Self {
            slot_code: slot_code.into(),
            listing_id: listing_id.into(),
            audience_scope: audience_scope.into(),
            platform_scope: None,
            region_scope: None,
            starts_at: starts_at.into(),
            ends_at: ends_at.into(),
        }
    }

    pub fn with_platform_scope(mut self, scope: impl Into<String>) -> Self {
        self.platform_scope = Some(scope.into());
        self
    }

    pub fn with_region_scope(mut self, regions: Vec<String>) -> Self {
        self.region_scope = Some(regions);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartsRetrieveRequest {
    pub chart_code: String,
    pub locale: Option<String>,
    pub platform_scope: Option<String>,
    pub snapshot_date: Option<String>,
}

impl ChartsRetrieveRequest {
    pub fn new(chart_code: impl Into<String>) -> Self {
        Self {
            chart_code: chart_code.into(),
            locale: None,
            platform_scope: None,
            snapshot_date: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_platform_scope(mut self, scope: impl Into<String>) -> Self {
        self.platform_scope = Some(scope.into());
        self
    }

    pub fn with_snapshot_date(mut self, date: impl Into<String>) -> Self {
        self.snapshot_date = Some(date.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListingsSearchRequest {
    pub query: Option<String>,
    pub category_id: Option<String>,
    pub ids: Option<Vec<String>>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl ListingsSearchRequest {
    pub fn new() -> Self {
        Self {
            query: None,
            category_id: None,
            ids: None,
            cursor: None,
            page_size: None,
        }
    }

    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn with_category_id(mut self, category_id: impl Into<String>) -> Self {
        self.category_id = Some(category_id.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricsRetrieveRequest {
    pub listing_id: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

impl MetricsRetrieveRequest {
    pub fn new(listing_id: impl Into<String>) -> Self {
        Self {
            listing_id: listing_id.into(),
            start_date: None,
            end_date: None,
        }
    }

    pub fn with_start_date(mut self, date: impl Into<String>) -> Self {
        self.start_date = Some(date.into());
        self
    }

    pub fn with_end_date(mut self, date: impl Into<String>) -> Self {
        self.end_date = Some(date.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicFeaturedListRequest {
    pub locale: Option<String>,
    pub platform: Option<String>,
    pub page_size: Option<i32>,
}

impl PublicFeaturedListRequest {
    pub fn new() -> Self {
        Self {
            locale: None,
            platform: None,
            page_size: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecommendationsListRequest {
    pub locale: Option<String>,
    pub platform: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl RecommendationsListRequest {
    pub fn new() -> Self {
        Self {
            locale: None,
            platform: None,
            cursor: None,
            page_size: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_platform(mut self, platform: impl Into<String>) -> Self {
        self.platform = Some(platform.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecentlyUpdatedListRequest {
    pub locale: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl RecentlyUpdatedListRequest {
    pub fn new() -> Self {
        Self {
            locale: None,
            cursor: None,
            page_size: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsListRequest {
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
    pub status: Option<String>,
}

impl EventsListRequest {
    pub fn new() -> Self {
        Self {
            cursor: None,
            page_size: None,
            status: None,
        }
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    pub fn with_status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventRetrieveRequest {
    pub event_id: String,
    pub locale: Option<String>,
}

impl EventRetrieveRequest {
    pub fn new(event_id: impl Into<String>) -> Self {
        Self {
            event_id: event_id.into(),
            locale: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchSuggestionsListRequest {
    pub query: String,
    pub locale: Option<String>,
}

impl SearchSuggestionsListRequest {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            locale: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchTrendingListRequest {
    pub locale: Option<String>,
    pub page_size: Option<i32>,
}

impl SearchTrendingListRequest {
    pub fn new() -> Self {
        Self {
            locale: None,
            page_size: None,
        }
    }

    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchHistoryListRequest {
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl SearchHistoryListRequest {
    pub fn new() -> Self {
        Self {
            cursor: None,
            page_size: None,
        }
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchHistoryUpsertRequest {
    pub query_text: String,
    pub filters_json: Option<String>,
    pub result_count: Option<i32>,
}

impl SearchHistoryUpsertRequest {
    pub fn new(query_text: impl Into<String>) -> Self {
        Self {
            query_text: query_text.into(),
            filters_json: None,
            result_count: None,
        }
    }

    pub fn with_filters_json(mut self, filters_json: impl Into<String>) -> Self {
        self.filters_json = Some(filters_json.into());
        self
    }

    pub fn with_result_count(mut self, result_count: i32) -> Self {
        self.result_count = Some(result_count);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHistoryClearRequest;

impl SearchHistoryClearRequest {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsPublisherOverviewRequest {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl AnalyticsPublisherOverviewRequest {
    pub fn new() -> Self {
        Self {
            date_from: None,
            date_to: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsPublisherListingsListRequest {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl AnalyticsPublisherListingsListRequest {
    pub fn new() -> Self {
        Self {
            date_from: None,
            date_to: None,
            cursor: None,
            page_size: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsPublisherListingRetrieveRequest {
    pub listing_id: String,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl AnalyticsPublisherListingRetrieveRequest {
    pub fn new(listing_id: impl Into<String>) -> Self {
        Self {
            listing_id: listing_id.into(),
            date_from: None,
            date_to: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsOperatorDashboardRequest {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl AnalyticsOperatorDashboardRequest {
    pub fn new() -> Self {
        Self {
            date_from: None,
            date_to: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsOperatorSearchRequest {
    pub query: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

impl AnalyticsOperatorSearchRequest {
    pub fn new() -> Self {
        Self {
            query: None,
            date_from: None,
            date_to: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedbackCreateRequest {
    pub feedback_type: String,
    pub content: String,
    pub contact: Option<String>,
    pub listing_id: Option<String>,
    pub app_key: Option<String>,
}

impl FeedbackCreateRequest {
    pub fn new(feedback_type: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            feedback_type: feedback_type.into(),
            content: content.into(),
            contact: None,
            listing_id: None,
            app_key: None,
        }
    }
}

/// Public expert roster lookup: the category filter, the ordering and the page
/// window the storefront's expert page asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpertsListRequest {
    pub category_code: Option<String>,
    /// `sort_weight_asc` (default) or `sort_weight_desc`.
    pub sort: Option<String>,
    pub cursor: Option<String>,
    pub page_size: Option<i32>,
}

impl ExpertsListRequest {
    pub fn new() -> Self {
        Self {
            category_code: None,
            sort: None,
            cursor: None,
            page_size: None,
        }
    }

    pub fn with_category_code(mut self, category_code: impl Into<String>) -> Self {
        self.category_code = Some(category_code.into());
        self
    }

    pub fn with_sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    pub fn with_page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }
}

/// Expert detail lookup addressed by either key space: the catalog row id or
/// the stable `expert_code` the curated roster is published under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpertRetrieveRequest {
    pub expert_ref: String,
}

impl ExpertRetrieveRequest {
    pub fn new(expert_ref: impl Into<String>) -> Self {
        Self {
            expert_ref: expert_ref.into(),
        }
    }
}

#[cfg(test)]
mod wire_casing_tests {
    use super::{CategoryLocalizationInput, CollectionItemInput, CollectionLocalizationInput};

    /// Nested request payloads follow the same camelCase wire convention as
    /// their OpenAPI schemas. `deny_unknown_fields` means a casing drift fails
    /// the whole operator request, so this pins the boundary explicitly.
    #[test]
    fn category_localization_accepts_camel_case() {
        let localization: CategoryLocalizationInput =
            serde_json::from_str(r#"{"locale":"zh-CN","displayName":"游戏","description":"休闲"}"#)
                .expect("camelCase localization payload must deserialize");
        assert_eq!(localization.locale, "zh-CN");
        assert_eq!(localization.display_name, "游戏");
        assert_eq!(localization.description.as_deref(), Some("休闲"));
    }

    #[test]
    fn collection_localization_accepts_camel_case() {
        let localization: CollectionLocalizationInput =
            serde_json::from_str(r#"{"locale":"en-US","displayName":"Games"}"#)
                .expect("camelCase localization payload must deserialize");
        assert_eq!(localization.display_name, "Games");
    }

    #[test]
    fn collection_item_accepts_camel_case() {
        let item: CollectionItemInput = serde_json::from_str(
            r#"{"listingId":"listing-1","sortOrder":10,"startsAt":"2026-01-01T00:00:00Z"}"#,
        )
        .expect("camelCase collection item payload must deserialize");
        assert_eq!(item.listing_id, "listing-1");
        assert_eq!(item.sort_order, Some(10));
        assert_eq!(item.starts_at.as_deref(), Some("2026-01-01T00:00:00Z"));
    }
}
