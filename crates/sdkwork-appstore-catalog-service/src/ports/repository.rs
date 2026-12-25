//! Repository port for catalog use cases.

use crate::context::AppstoreRequestContext;
use crate::domain::models::{
    CatalogChartSnapshot, CatalogCollection, CatalogCollectionItem, CatalogCollectionLocalization,
    CatalogFeaturedSlot, Category, CategoryId, CategoryLocalization, CollectionId,
    ExpertCatalogEntry, ListingMetricSnapshot, ListingSummary, SearchHistoryEntry,
    SearchSuggestion, TrendingTerm,
};
use crate::error::AppstoreServiceResult;

/// Ranking applied to the public expert roster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpertSortOrder {
    /// Lightest weight first: the curated editorial order (default).
    SortWeightAsc,
    /// Heaviest weight first.
    SortWeightDesc,
}

impl ExpertSortOrder {
    pub const SORT_WEIGHT_ASC: &'static str = "sort_weight_asc";
    pub const SORT_WEIGHT_DESC: &'static str = "sort_weight_desc";

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SortWeightAsc => Self::SORT_WEIGHT_ASC,
            Self::SortWeightDesc => Self::SORT_WEIGHT_DESC,
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            Self::SORT_WEIGHT_ASC => Some(Self::SortWeightAsc),
            Self::SORT_WEIGHT_DESC => Some(Self::SortWeightDesc),
            _ => None,
        }
    }
}

/// One expert roster page lookup: the public filter, the ordering and the
/// keyset window. `limit` is the number of rows the store may return, so the
/// service asks for one extra row to detect a following page without a count.
#[derive(Debug, Clone, Copy)]
pub struct ExpertCatalogQuery<'a> {
    pub category_code: Option<&'a str>,
    pub order: ExpertSortOrder,
    /// Opaque keyset cursor of the previous page (`"{sort_weight}:{id}"`).
    pub cursor: Option<&'a str>,
    pub limit: i32,
}

#[async_trait::async_trait]
pub trait CatalogRepositoryPort: Send + Sync {
    async fn find_categories(
        &self,
        context: &AppstoreRequestContext,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Category>>;

    /// Storefront listing: only active rows, filtered before pagination.
    ///
    /// Filtering `find_categories` after the page was cut dropped active rows
    /// whenever an inactive category sat inside the limit window and could even
    /// report `has_more = false` while active rows remained.
    async fn find_active_categories(
        &self,
        context: &AppstoreRequestContext,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Category>>;

    /// One page of the operator category tree scoped to a parent.
    ///
    /// `parent_id = Some(id)` lists the direct children; `root_only = true`
    /// (with no parent) lists categories without a parent; both `None`/`false`
    /// keeps the legacy flat listing. Deleted rows never appear.
    async fn find_category_children(
        &self,
        context: &AppstoreRequestContext,
        parent_id: Option<&str>,
        root_only: bool,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Category>>;

    /// One page of the public-market category tree (`organization_id = 0`,
    /// active rows only) scoped to a parent.
    async fn find_public_category_children(
        &self,
        context: &AppstoreRequestContext,
        parent_id: Option<&str>,
        root_only: bool,
        keyword: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Category>>;

    async fn find_category_by_id(
        &self,
        context: &AppstoreRequestContext,
        category_id: &CategoryId,
    ) -> AppstoreServiceResult<Option<Category>>;

    /// Includes soft-deleted rows because `(tenant, category_code)` stays
    /// unique across the whole table; the create path uses this for its
    /// uniqueness pre-check.
    async fn find_category_by_code(
        &self,
        context: &AppstoreRequestContext,
        category_code: &str,
    ) -> AppstoreServiceResult<Option<Category>>;

    async fn find_category_localizations(
        &self,
        context: &AppstoreRequestContext,
        category_id: &CategoryId,
    ) -> AppstoreServiceResult<Vec<CategoryLocalization>>;

    /// Localizations for many categories in one query.
    ///
    /// A list page with 200 rows used to issue one localization query per row;
    /// the cascade's per-level paging made that N+1 visible again, so list
    /// readers group one batched answer instead.
    async fn find_category_localizations_for_ids(
        &self,
        context: &AppstoreRequestContext,
        category_ids: &[CategoryId],
    ) -> AppstoreServiceResult<std::collections::HashMap<CategoryId, Vec<CategoryLocalization>>>;

    async fn insert_category(
        &self,
        context: &AppstoreRequestContext,
        category: &Category,
    ) -> AppstoreServiceResult<()>;

    async fn update_category(
        &self,
        context: &AppstoreRequestContext,
        category: &Category,
    ) -> AppstoreServiceResult<()>;

    /// Persist the recalculated levels of a moved subtree in one transaction.
    ///
    /// A re-parent shifts every descendant by the same delta; writing them
    /// individually would leave the tree half-shifted when one row fails.
    async fn update_category_levels(
        &self,
        context: &AppstoreRequestContext,
        levels: &[(String, i32)],
    ) -> AppstoreServiceResult<()>;

    async fn upsert_category_localization(
        &self,
        context: &AppstoreRequestContext,
        localization: &CategoryLocalization,
    ) -> AppstoreServiceResult<()>;

    async fn find_collections(
        &self,
        context: &AppstoreRequestContext,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<CatalogCollection>>;

    /// Public-market editorial collections (`organization_id = 0`,
    /// non-archived) with optional keyword search.
    async fn find_public_collections(
        &self,
        context: &AppstoreRequestContext,
        keyword: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<CatalogCollection>>;

    async fn find_collection_by_id(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> AppstoreServiceResult<Option<CatalogCollection>>;

    async fn find_collection_by_code(
        &self,
        context: &AppstoreRequestContext,
        collection_code: &str,
    ) -> AppstoreServiceResult<Option<CatalogCollection>>;

    async fn find_collection_localizations(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> AppstoreServiceResult<Vec<CatalogCollectionLocalization>>;

    async fn find_collection_items(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> AppstoreServiceResult<Vec<CatalogCollectionItem>>;

    async fn insert_collection(
        &self,
        context: &AppstoreRequestContext,
        collection: &CatalogCollection,
    ) -> AppstoreServiceResult<()>;

    async fn update_collection(
        &self,
        context: &AppstoreRequestContext,
        collection: &CatalogCollection,
    ) -> AppstoreServiceResult<()>;

    async fn upsert_collection_localization(
        &self,
        context: &AppstoreRequestContext,
        localization: &CatalogCollectionLocalization,
    ) -> AppstoreServiceResult<()>;

    async fn delete_collection_items(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
    ) -> AppstoreServiceResult<()>;

    /// Atomically replaces all items of a collection (delete + insert in one
    /// transaction) so a failed update never leaves the collection empty.
    async fn replace_collection_items(
        &self,
        context: &AppstoreRequestContext,
        collection_id: &CollectionId,
        items: &[CatalogCollectionItem],
    ) -> AppstoreServiceResult<()>;

    async fn insert_collection_item(
        &self,
        context: &AppstoreRequestContext,
        item: &CatalogCollectionItem,
    ) -> AppstoreServiceResult<()>;

    async fn find_featured_slots(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<Vec<CatalogFeaturedSlot>>;

    /// Public-market featured slots (`organization_id = 0`, active) with
    /// optional keyword search.
    async fn find_public_featured_slots(
        &self,
        context: &AppstoreRequestContext,
        keyword: Option<&str>,
    ) -> AppstoreServiceResult<Vec<CatalogFeaturedSlot>>;

    async fn find_featured_slot_by_code(
        &self,
        context: &AppstoreRequestContext,
        slot_code: &str,
    ) -> AppstoreServiceResult<Option<CatalogFeaturedSlot>>;

    async fn upsert_featured_slot(
        &self,
        context: &AppstoreRequestContext,
        slot: &CatalogFeaturedSlot,
    ) -> AppstoreServiceResult<()>;

    async fn find_chart_snapshot(
        &self,
        context: &AppstoreRequestContext,
        chart_code: &str,
        snapshot_date: &str,
        locale: &str,
        platform_scope: &str,
    ) -> AppstoreServiceResult<Option<CatalogChartSnapshot>>;

    async fn find_latest_chart_snapshot(
        &self,
        context: &AppstoreRequestContext,
        chart_code: &str,
        locale: &str,
        platform_scope: &str,
    ) -> AppstoreServiceResult<Option<CatalogChartSnapshot>>;

    async fn search_listings(
        &self,
        context: &AppstoreRequestContext,
        query: Option<&str>,
        category_id: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
        listing_ids: Option<&[String]>,
    ) -> AppstoreServiceResult<Vec<ListingSummary>>;

    async fn find_metric_snapshots(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        start_date: Option<&str>,
        end_date: Option<&str>,
    ) -> AppstoreServiceResult<Vec<ListingMetricSnapshot>>;

    async fn find_listings_by_ids(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: &[String],
        locale: Option<&str>,
    ) -> AppstoreServiceResult<Vec<ListingSummary>>;

    async fn find_recently_updated_listings(
        &self,
        context: &AppstoreRequestContext,
        locale: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<ListingSummary>>;

    async fn find_event_collections(
        &self,
        context: &AppstoreRequestContext,
        status: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<CatalogCollection>>;

    async fn find_listing_name_suggestions(
        &self,
        context: &AppstoreRequestContext,
        prefix: &str,
        locale: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<SearchSuggestion>>;

    async fn find_trending_term_suggestions(
        &self,
        context: &AppstoreRequestContext,
        prefix: &str,
        locale: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<SearchSuggestion>>;

    async fn find_trending_terms(
        &self,
        context: &AppstoreRequestContext,
        locale: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<TrendingTerm>>;

    async fn find_search_history(
        &self,
        context: &AppstoreRequestContext,
        user_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<SearchHistoryEntry>>;

    async fn insert_search_history(
        &self,
        context: &AppstoreRequestContext,
        entry: &SearchHistoryEntry,
    ) -> AppstoreServiceResult<()>;

    async fn clear_search_history(
        &self,
        context: &AppstoreRequestContext,
        user_id: &str,
    ) -> AppstoreServiceResult<()>;

    async fn find_publisher_id_by_owner(
        &self,
        context: &AppstoreRequestContext,
        owner_user_id: &str,
    ) -> AppstoreServiceResult<Option<String>>;

    /// Finds the publisher id whose member roster contains `user_id`
    /// (owner aside), so invited members resolve the same publisher-scoped
    /// surfaces as owners.
    async fn find_publisher_id_by_member(
        &self,
        context: &AppstoreRequestContext,
        user_id: &str,
    ) -> AppstoreServiceResult<Option<String>>;

    async fn aggregate_publisher_metrics(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        date_from: Option<&str>,
        date_to: Option<&str>,
    ) -> AppstoreServiceResult<crate::domain::models::PublisherAnalyticsOverview>;

    async fn list_publisher_listing_metrics(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        date_from: Option<&str>,
        date_to: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<crate::domain::models::PublisherListingMetricsSummary>>;

    async fn listing_belongs_to_publisher(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &str,
        publisher_id: &str,
    ) -> AppstoreServiceResult<bool>;

    async fn count_operator_dashboard_stats(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<crate::domain::models::OperatorDashboardStats>;

    async fn find_operator_search_analytics(
        &self,
        context: &AppstoreRequestContext,
        query: Option<&str>,
        date_from: Option<&str>,
        date_to: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<crate::domain::models::OperatorSearchAnalytics>;

    async fn insert_feedback(
        &self,
        context: &AppstoreRequestContext,
        feedback: &crate::domain::models::Feedback,
    ) -> AppstoreServiceResult<()>;

    /// Public expert roster page from `appstore_expert_catalog`: published and
    /// not deleted rows only, ordered by `sort_weight` (then `id`) so the
    /// keyset cursor in [`ExpertCatalogQuery::cursor`] is a stable total order.
    async fn find_expert_catalog_entries(
        &self,
        context: &AppstoreRequestContext,
        query: ExpertCatalogQuery<'_>,
    ) -> AppstoreServiceResult<Vec<ExpertCatalogEntry>>;

    /// One published expert addressed by catalog row id **or** `expert_code`;
    /// the two key spaces are resolved in a single lookup because both are
    /// stable public identifiers of the curated roster.
    async fn find_expert_catalog_entry(
        &self,
        context: &AppstoreRequestContext,
        expert_ref: &str,
    ) -> AppstoreServiceResult<Option<ExpertCatalogEntry>>;

    /// Whether the organization already owns a featured slot with `slot_code`.
    async fn featured_slot_code_exists(
        &self,
        context: &AppstoreRequestContext,
        slot_code: &str,
    ) -> AppstoreServiceResult<bool>;

    /// Resolve the organization-owned listing mirroring a public listing
    /// (same slug), cloning the public listing into the organization when it
    /// is missing.
    async fn resolve_or_clone_org_listing(
        &self,
        context: &AppstoreRequestContext,
        public_listing_id: &str,
    ) -> AppstoreServiceResult<String>;

    /// Whether the tenant has switched on listing role restriction. Consumer
    /// list queries append the role predicate only when this is true.
    async fn listing_role_policy_enabled(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<bool>;
}
