//! Catalog service entrypoint.

use chrono::{DateTime, Utc};

use sdkwork_appstore_authorization::{missing_scope_message, scope_granted};
use uuid::Uuid;

use crate::context::AppstoreRequestContext;
use crate::domain::commands::{
    AnalyticsOperatorDashboardRequest, AnalyticsOperatorSearchRequest,
    AnalyticsPublisherListingRetrieveRequest, AnalyticsPublisherListingsListRequest,
    AnalyticsPublisherOverviewRequest, CategoriesListRequest, CategoryCreateRequest,
    CategoryLocalizationInput, CategoryRetrieveRequest, CategoryUpdateRequest,
    ChartsRetrieveRequest, CollectionCreateRequest, CollectionItemsUpsertRequest,
    CollectionRetrieveRequest, CollectionUpdateRequest, CollectionsListRequest,
    EventRetrieveRequest, EventsListRequest, ExpertRetrieveRequest, ExpertsListRequest,
    FeaturedListRequest, FeaturedUpsertRequest, FeedbackCreateRequest, HomeRetrieveRequest,
    ListingsSearchRequest, MetricsRetrieveRequest, PublicCategoryImportRequest,
    PublicCollectionImportRequest, PublicFeaturedListRequest, PublicFeaturedSlotImportRequest,
    RecentlyUpdatedListRequest, RecommendationsListRequest, SearchHistoryClearRequest,
    SearchHistoryListRequest, SearchHistoryUpsertRequest, SearchSuggestionsListRequest,
    SearchTrendingListRequest,
};
use crate::domain::models::{
    category_descendant_levels, category_has_children, category_is_descendant_of,
    category_subtree_height, derive_category_level, slugify_category_code, AudienceScope,
    CatalogChartSnapshot, CatalogCollection, CatalogCollectionItem, CatalogCollectionLocalization,
    CatalogFeaturedSlot, Category, CategoryId, CategoryLocalization, CategoryStatus,
    CategoryWithLocalizations, CollectionId, CollectionStatus, CollectionType, CollectionWithItems,
    FeaturedSlotId, FeaturedSlotStatus, Feedback, ListingSummary, PlatformScope,
    SearchHistoryEntry, CATEGORY_MAX_DEPTH,
};
use crate::domain::results::{
    AnalyticsOperatorDashboardResult, AnalyticsOperatorSearchResult,
    AnalyticsPublisherListingRetrieveResult, AnalyticsPublisherListingsListResult,
    AnalyticsPublisherOverviewResult, CategoriesListResult, CategoryCreateResult,
    CategoryRetrieveResult, CategoryUpdateResult, ChartsRetrieveResult, CollectionCreateResult,
    CollectionItemsUpsertResult, CollectionRetrieveResult, CollectionUpdateResult,
    CollectionsListResult, EventRetrieveResult, EventsListResult, ExpertRetrieveResult,
    ExpertsListResult, FeaturedListResult, FeaturedUpsertResult, FeedbackCreateResult,
    HomeRetrieveResult, ListingsSearchResult, MetricsRetrieveResult, PublicFeaturedListResult,
    RecentlyUpdatedListResult, RecommendationsListResult, SearchHistoryClearResult,
    SearchHistoryListResult, SearchHistoryUpsertResult, SearchSuggestionsListResult,
    SearchTrendingListResult,
};
use crate::error::{AppstoreServiceError, AppstoreServiceResult};
use crate::ports::repository::CatalogRepositoryPort;
use crate::ports::search_federation::CatalogSearchFederationPort;
use crate::service::expert_catalog::{paginate_experts, ExpertListQuery};
use std::sync::Arc;

#[async_trait::async_trait]
pub trait CatalogOperations {
    async fn home_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: HomeRetrieveRequest,
    ) -> AppstoreServiceResult<HomeRetrieveResult>;

    async fn categories_list(
        &self,
        context: &AppstoreRequestContext,
        request: CategoriesListRequest,
    ) -> AppstoreServiceResult<CategoriesListResult>;

    async fn category_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: CategoryRetrieveRequest,
    ) -> AppstoreServiceResult<CategoryRetrieveResult>;

    async fn category_create(
        &self,
        context: &AppstoreRequestContext,
        request: CategoryCreateRequest,
    ) -> AppstoreServiceResult<CategoryCreateResult>;

    async fn category_update(
        &self,
        context: &AppstoreRequestContext,
        request: CategoryUpdateRequest,
    ) -> AppstoreServiceResult<CategoryUpdateResult>;

    async fn collections_list(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionsListRequest,
    ) -> AppstoreServiceResult<CollectionsListResult>;

    async fn collection_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionRetrieveRequest,
    ) -> AppstoreServiceResult<CollectionRetrieveResult>;

    async fn collection_create(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionCreateRequest,
    ) -> AppstoreServiceResult<CollectionCreateResult>;

    async fn collection_update(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionUpdateRequest,
    ) -> AppstoreServiceResult<CollectionUpdateResult>;

    async fn collection_items_upsert(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionItemsUpsertRequest,
    ) -> AppstoreServiceResult<CollectionItemsUpsertResult>;

    async fn featured_list(
        &self,
        context: &AppstoreRequestContext,
        request: FeaturedListRequest,
    ) -> AppstoreServiceResult<FeaturedListResult>;

    async fn featured_upsert(
        &self,
        context: &AppstoreRequestContext,
        request: FeaturedUpsertRequest,
    ) -> AppstoreServiceResult<FeaturedUpsertResult>;

    async fn charts_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: ChartsRetrieveRequest,
    ) -> AppstoreServiceResult<ChartsRetrieveResult>;

    async fn listings_search(
        &self,
        context: &AppstoreRequestContext,
        request: ListingsSearchRequest,
    ) -> AppstoreServiceResult<ListingsSearchResult>;

    async fn metrics_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: MetricsRetrieveRequest,
    ) -> AppstoreServiceResult<MetricsRetrieveResult>;

    async fn public_featured_list(
        &self,
        context: &AppstoreRequestContext,
        request: PublicFeaturedListRequest,
    ) -> AppstoreServiceResult<PublicFeaturedListResult>;

    async fn recommendations_list(
        &self,
        context: &AppstoreRequestContext,
        request: RecommendationsListRequest,
    ) -> AppstoreServiceResult<RecommendationsListResult>;

    async fn recently_updated_list(
        &self,
        context: &AppstoreRequestContext,
        request: RecentlyUpdatedListRequest,
    ) -> AppstoreServiceResult<RecentlyUpdatedListResult>;

    async fn events_list(
        &self,
        context: &AppstoreRequestContext,
        request: EventsListRequest,
    ) -> AppstoreServiceResult<EventsListResult>;

    async fn event_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: EventRetrieveRequest,
    ) -> AppstoreServiceResult<EventRetrieveResult>;

    async fn search_suggestions_list(
        &self,
        context: &AppstoreRequestContext,
        request: SearchSuggestionsListRequest,
    ) -> AppstoreServiceResult<SearchSuggestionsListResult>;

    async fn search_trending_list(
        &self,
        context: &AppstoreRequestContext,
        request: SearchTrendingListRequest,
    ) -> AppstoreServiceResult<SearchTrendingListResult>;

    async fn search_history_list(
        &self,
        context: &AppstoreRequestContext,
        request: SearchHistoryListRequest,
    ) -> AppstoreServiceResult<SearchHistoryListResult>;

    async fn search_history_upsert(
        &self,
        context: &AppstoreRequestContext,
        request: SearchHistoryUpsertRequest,
    ) -> AppstoreServiceResult<SearchHistoryUpsertResult>;

    async fn search_history_clear(
        &self,
        context: &AppstoreRequestContext,
        request: SearchHistoryClearRequest,
    ) -> AppstoreServiceResult<SearchHistoryClearResult>;

    async fn analytics_publisher_overview_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsPublisherOverviewRequest,
    ) -> AppstoreServiceResult<AnalyticsPublisherOverviewResult>;

    async fn analytics_publisher_listings_list(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsPublisherListingsListRequest,
    ) -> AppstoreServiceResult<AnalyticsPublisherListingsListResult>;

    async fn analytics_publisher_listings_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsPublisherListingRetrieveRequest,
    ) -> AppstoreServiceResult<AnalyticsPublisherListingRetrieveResult>;

    async fn analytics_operator_dashboard_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsOperatorDashboardRequest,
    ) -> AppstoreServiceResult<AnalyticsOperatorDashboardResult>;

    async fn analytics_operator_search_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsOperatorSearchRequest,
    ) -> AppstoreServiceResult<AnalyticsOperatorSearchResult>;

    async fn feedback_create(
        &self,
        context: &AppstoreRequestContext,
        request: FeedbackCreateRequest,
    ) -> AppstoreServiceResult<FeedbackCreateResult>;

    /// Public expert roster page read from the expert catalog store.
    async fn experts_list(
        &self,
        context: &AppstoreRequestContext,
        request: ExpertsListRequest,
    ) -> AppstoreServiceResult<ExpertsListResult>;

    /// One expert addressed by catalog row id or by `expert_code`.
    async fn expert_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: ExpertRetrieveRequest,
    ) -> AppstoreServiceResult<ExpertRetrieveResult>;

    /// Operator-facing category listing that returns every non-deleted status.
    async fn admin_categories_list(
        &self,
        context: &AppstoreRequestContext,
        request: CategoriesListRequest,
    ) -> AppstoreServiceResult<CategoriesListResult>;

    /// Operator-facing collection listing that returns every non-deleted status.
    async fn admin_collections_list(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionsListRequest,
    ) -> AppstoreServiceResult<CollectionsListResult>;

    /// Operator-facing featured-slot listing that returns every slot regardless
    /// of its visibility window.
    async fn admin_featured_list(
        &self,
        context: &AppstoreRequestContext,
        request: FeaturedListRequest,
    ) -> AppstoreServiceResult<FeaturedListResult>;

    /// Public-market category page (tenant-global tier, active categories).
    async fn admin_public_categories_list(
        &self,
        context: &AppstoreRequestContext,
        request: CategoriesListRequest,
    ) -> AppstoreServiceResult<CategoriesListResult>;

    /// Clone one tenant-global public category (with its public ancestor chain)
    /// into the caller's organization.
    async fn import_public_category(
        &self,
        context: &AppstoreRequestContext,
        request: PublicCategoryImportRequest,
    ) -> AppstoreServiceResult<CategoryCreateResult>;

    /// Public-market editorial collection page (tenant-global tier).
    async fn admin_public_collections_list(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionsListRequest,
    ) -> AppstoreServiceResult<CollectionsListResult>;

    /// Clone one tenant-global public collection into the caller's
    /// organization, resolving or cloning its member listings.
    async fn import_public_collection(
        &self,
        context: &AppstoreRequestContext,
        request: PublicCollectionImportRequest,
    ) -> AppstoreServiceResult<CollectionCreateResult>;

    /// Public-market featured slot page (tenant-global tier).
    async fn admin_public_featured_list(
        &self,
        context: &AppstoreRequestContext,
        request: FeaturedListRequest,
    ) -> AppstoreServiceResult<FeaturedListResult>;

    /// Clone one tenant-global public featured slot into the caller's
    /// organization, resolving or cloning its promoted listing.
    async fn import_public_featured_slot(
        &self,
        context: &AppstoreRequestContext,
        request: PublicFeaturedSlotImportRequest,
    ) -> AppstoreServiceResult<FeaturedUpsertResult>;
}

#[derive(Clone)]
pub struct CatalogService<R> {
    repository: R,
    search_federation: Option<Arc<dyn CatalogSearchFederationPort>>,
}

impl<R: std::fmt::Debug> std::fmt::Debug for CatalogService<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CatalogService")
            .field("repository", &self.repository)
            .field("search_federation", &self.search_federation.is_some())
            .finish()
    }
}

impl<R> CatalogService<R> {
    pub fn new(repository: R) -> Self {
        Self {
            repository,
            search_federation: None,
        }
    }

    pub fn with_search_federation(mut self, port: Arc<dyn CatalogSearchFederationPort>) -> Self {
        self.search_federation = Some(port);
        self
    }
}

impl<R: CatalogRepositoryPort> CatalogService<R> {
    async fn load_all_categories(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<Vec<Category>> {
        let mut categories = Vec::new();
        let mut cursor: Option<String> = None;
        // The repository cursor is `"{sort_order}:{category_id}"`; page until
        // exhausted so subtree validation never silently truncates the tree.
        for _ in 0..50 {
            let page = self
                .repository
                .find_categories(context, cursor.as_deref(), 200)
                .await?;
            if page.is_empty() {
                break;
            }
            let page_len = page.len();
            if let Some(last) = page.last() {
                cursor = Some(format!("{}:{}", last.sort_order, last.id.as_str()));
            }
            categories.extend(page);
            if page_len < 200 {
                break;
            }
        }
        Ok(categories)
    }

    /// Derive a stable, unique code for a create that omitted `categoryCode`.
    ///
    /// The display name seeds a readable slug; names without ASCII content (or
    /// an empty localization list) fall back to a generated id. A short random
    /// suffix is appended only when the readable candidate is already taken, so
    /// repeated names never collide and the unique `(tenant, code)` constraint
    /// is not turned into an opaque database error.
    async fn auto_category_code(
        &self,
        context: &AppstoreRequestContext,
        localizations: &[CategoryLocalizationInput],
    ) -> AppstoreServiceResult<String> {
        // Prefer the Simplified Chinese name, but fall back to any localization
        // with ASCII content when the Chinese name slugifies to nothing (for
        // example a pure-Chinese name next to an English translation).
        let mut slug = localizations
            .iter()
            .find(|entry| entry.locale.eq_ignore_ascii_case("zh-CN"))
            .map(|entry| slugify_category_code(entry.display_name.trim()))
            .unwrap_or_default();
        if slug.is_empty() {
            slug = localizations
                .iter()
                .map(|entry| slugify_category_code(entry.display_name.trim()))
                .find(|candidate| !candidate.is_empty())
                .unwrap_or_default();
        }
        let base = if slug.is_empty() {
            format!("cat-{}", short_id())
        } else {
            slug
        };
        for attempt in 0..5 {
            let candidate = if attempt == 0 {
                base.clone()
            } else {
                format!("{base}-{}", short_id())
            };
            if self
                .repository
                .find_category_by_code(context, &candidate)
                .await?
                .is_none()
            {
                return Ok(candidate);
            }
        }
        Ok(format!("cat-{}", Uuid::new_v4().simple()))
    }
}

fn short_id() -> String {
    Uuid::new_v4().simple().to_string()[..8].to_string()
}

fn require_scope(context: &AppstoreRequestContext, required: &str) -> AppstoreServiceResult<()> {
    if scope_granted(&context.permission_scopes, required) {
        Ok(())
    } else {
        Err(AppstoreServiceError::PermissionDenied(
            missing_scope_message(required),
        ))
    }
}

fn require_user_id(context: &AppstoreRequestContext) -> AppstoreServiceResult<String> {
    context
        .user_id
        .as_ref()
        .filter(|id| !id.trim().is_empty())
        .cloned()
        .ok_or_else(|| {
            AppstoreServiceError::PermissionDenied("Authenticated user is required".to_string())
        })
}

async fn resolve_publisher_id<R: CatalogRepositoryPort>(
    repository: &R,
    context: &AppstoreRequestContext,
) -> AppstoreServiceResult<String> {
    let user_id = require_user_id(context)?;
    // Owner first; invited members reach the same publisher-scoped surfaces
    // instead of dead-ending on a profile they can never own (one publisher
    // per organization).
    repository
        .find_publisher_id_by_owner(context, &user_id)
        .await?
        .or(repository
            .find_publisher_id_by_member(context, &user_id)
            .await?)
        .ok_or_else(|| {
            AppstoreServiceError::NotFound(
                "Publisher profile not found for current user".to_string(),
            )
        })
}

fn listing_ids_from_chart_ranking(ranking: &serde_json::Value) -> Vec<String> {
    match ranking {
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(|item| match item {
                serde_json::Value::String(id) => Some(id.clone()),
                serde_json::Value::Object(obj) => obj
                    .get("listing_id")
                    .or_else(|| obj.get("listingId"))
                    .and_then(|value| value.as_str())
                    .map(str::to_owned),
                _ => None,
            })
            .collect(),
        serde_json::Value::Object(obj) => ["entries", "listings", "items", "ranking"]
            .iter()
            .find_map(|key| obj.get(*key))
            .map(|value| listing_ids_from_chart_ranking(value))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

fn merge_recommendation_listing_ids(
    featured_slots: &[CatalogFeaturedSlot],
    chart_ids: &[String],
) -> Vec<String> {
    let mut merged = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for slot in featured_slots {
        if seen.insert(slot.listing_id.clone()) {
            merged.push(slot.listing_id.clone());
        }
    }
    for id in chart_ids {
        if seen.insert(id.clone()) {
            merged.push(id.clone());
        }
    }

    merged
}

fn paginate_id_list(
    ids: &[String],
    cursor: Option<&str>,
    limit: i32,
) -> (Vec<String>, Option<String>, bool) {
    let start = cursor
        .and_then(|cursor_id| ids.iter().position(|id| id == cursor_id))
        .map(|index| index + 1)
        .unwrap_or(0);
    let page_ids: Vec<String> = ids
        .iter()
        .skip(start)
        .take(limit as usize)
        .cloned()
        .collect();
    let has_more = start + page_ids.len() < ids.len();
    let next_cursor = if has_more {
        page_ids.last().cloned()
    } else {
        None
    };
    (page_ids, next_cursor, has_more)
}

fn order_listings_by_ids(listings: Vec<ListingSummary>, ids: &[String]) -> Vec<ListingSummary> {
    let mut by_id = listings
        .into_iter()
        .map(|listing| (listing.id.clone(), listing))
        .collect::<std::collections::HashMap<_, _>>();
    ids.iter().filter_map(|id| by_id.remove(id)).collect()
}

fn is_event_collection(collection: &CatalogCollection) -> bool {
    collection.status == CollectionStatus::Published
        && collection.starts_at.is_some()
        && collection.ends_at.is_some()
}

#[async_trait::async_trait]
impl<R> CatalogOperations for CatalogService<R>
where
    R: CatalogRepositoryPort,
{
    async fn home_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: HomeRetrieveRequest,
    ) -> AppstoreServiceResult<HomeRetrieveResult> {
        let now = Utc::now();
        // Public storefront home: only public-audience, in-window featured
        // slots pointing at visible listings, published collections, and
        // chart rankings re-checked against current visibility.
        let featured_slots: Vec<CatalogFeaturedSlot> = self
            .repository
            .find_featured_slots(context)
            .await?
            .into_iter()
            .filter(|slot| featured_slot_is_public(slot, now))
            .collect();
        let slot_visible_ids = self
            .visible_listing_ids(
                context,
                featured_slots.iter().map(|slot| slot.listing_id.clone()),
            )
            .await;
        let featured_slots: Vec<CatalogFeaturedSlot> = featured_slots
            .into_iter()
            .filter(|slot| slot_visible_ids.contains(&slot.listing_id))
            .collect();

        let candidates: Vec<CatalogCollection> = self
            .repository
            .find_collections(context, None, 20)
            .await?
            .into_iter()
            .filter(collection_is_public)
            .collect();
        let mut collections = Vec::new();
        for collection in candidates {
            let items = self
                .repository
                .find_collection_items(context, &collection.id)
                .await?;
            let had_items = !items.is_empty();
            let items = self.filter_visible_collection_items(context, items).await?;
            if had_items && items.is_empty() {
                continue;
            }
            collections.push(collection);
        }

        let chart_locale = request.locale.as_deref().unwrap_or("en-US");
        let latest_chart = self
            .repository
            .find_latest_chart_snapshot(context, "top", chart_locale, "ALL")
            .await?;
        let charts: Vec<CatalogChartSnapshot> = latest_chart.into_iter().collect();
        let chart_visible_ids = self
            .visible_listing_ids(
                context,
                charts
                    .iter()
                    .flat_map(|snapshot| chart_ranking_listing_ids(&snapshot.ranking)),
            )
            .await;
        let charts: Vec<CatalogChartSnapshot> = charts
            .into_iter()
            .map(|mut snapshot| {
                snapshot.ranking = filter_chart_ranking(&snapshot.ranking, &chart_visible_ids);
                snapshot
            })
            .collect();

        Ok(HomeRetrieveResult::new(
            "appstore.catalog.home.retrieve",
            featured_slots,
            collections,
            charts,
        ))
    }

    async fn categories_list(
        &self,
        context: &AppstoreRequestContext,
        request: CategoriesListRequest,
    ) -> AppstoreServiceResult<CategoriesListResult> {
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let categories = self
            .repository
            .find_active_categories(context, request.cursor.as_deref(), limit + 1)
            .await?;

        let has_more = categories.len() > limit as usize;
        let categories: Vec<Category> = categories.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            categories
                .last()
                .map(|category| format!("{}:{}", category.sort_order, category.id.as_str()))
        } else {
            None
        };

        let category_ids: Vec<CategoryId> = categories
            .iter()
            .map(|category| category.id.clone())
            .collect();
        let mut localizations_by_id = self
            .repository
            .find_category_localizations_for_ids(context, &category_ids)
            .await?;
        let result_categories = categories
            .into_iter()
            .map(|category| {
                let localizations = localizations_by_id.remove(&category.id).unwrap_or_default();
                CategoryWithLocalizations {
                    category,
                    localizations,
                }
            })
            .collect();

        Ok(CategoriesListResult::new(
            "appstore.catalog.categories.list",
            result_categories,
            next_cursor,
            has_more,
        ))
    }

    async fn category_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: CategoryRetrieveRequest,
    ) -> AppstoreServiceResult<CategoryRetrieveResult> {
        let category_id = CategoryId::new(&request.category_id);
        let category = self
            .repository
            .find_category_by_id(context, &category_id)
            .await?;

        match category {
            Some(category) if category.status == CategoryStatus::Active => {
                let localizations = self
                    .repository
                    .find_category_localizations(context, &category_id)
                    .await?;
                Ok(CategoryRetrieveResult::found(
                    "appstore.catalog.categories.retrieve",
                    CategoryWithLocalizations {
                        category,
                        localizations,
                    },
                ))
            }
            _ => Ok(CategoryRetrieveResult::not_found(
                "appstore.catalog.categories.retrieve",
            )),
        }
    }

    async fn category_create(
        &self,
        context: &AppstoreRequestContext,
        request: CategoryCreateRequest,
    ) -> AppstoreServiceResult<CategoryCreateResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let requested_code = request
            .category_code
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty());
        let category_code = match requested_code {
            Some(code) => {
                let existing = self.repository.find_category_by_code(context, code).await?;
                if existing.is_some() {
                    return Err(AppstoreServiceError::AlreadyExists(format!(
                        "Category code already exists: {code}"
                    )));
                }
                code.to_string()
            }
            // The operator form no longer asks for a code; the backend derives
            // one from the display name and keeps it unique.
            None => {
                self.auto_category_code(context, &request.localizations)
                    .await?
            }
        };

        let now = Utc::now();
        let category_id = CategoryId::new(Uuid::new_v4().to_string());

        let parent_level = if let Some(parent_id) = request.parent_category_id.as_deref() {
            let parent = self
                .repository
                .find_category_by_id(context, &CategoryId::new(parent_id.to_string()))
                .await?
                .ok_or_else(|| {
                    AppstoreServiceError::ValidationFailed(format!(
                        "Parent category not found: {parent_id}"
                    ))
                })?;
            Some(parent.category_level)
        } else {
            None
        };
        let category_level = derive_category_level(parent_level, request.category_level)
            .map_err(AppstoreServiceError::ValidationFailed)?;

        let category = Category {
            id: category_id.clone(),
            tenant_id: context.tenant_id.clone(),
            category_code,
            parent_category_id: request.parent_category_id,
            category_level,
            status: CategoryStatus::Active,
            sort_order: request.sort_order.unwrap_or(0),
            icon_media_resource_id: request.icon_media_resource_id,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_category(context, &category).await?;

        let mut localizations = Vec::new();
        for loc_input in request.localizations {
            let loc = CategoryLocalization {
                id: Uuid::new_v4().to_string(),
                tenant_id: context.tenant_id.clone(),
                category_id: category_id.clone(),
                locale: loc_input.locale,
                display_name: loc_input.display_name,
                description: loc_input.description,
                created_at: now,
                updated_at: now,
            };
            self.repository
                .upsert_category_localization(context, &loc)
                .await?;
            localizations.push(loc);
        }

        Ok(CategoryCreateResult::created(
            "appstore.catalog.categories.create",
            category,
            localizations,
        ))
    }

    async fn category_update(
        &self,
        context: &AppstoreRequestContext,
        request: CategoryUpdateRequest,
    ) -> AppstoreServiceResult<CategoryUpdateResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let category_id = CategoryId::new(&request.category_id);

        let mut category = self
            .repository
            .find_category_by_id(context, &category_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Category not found: {}",
                    request.category_id
                ))
            })?;

        let mut updated_fields = Vec::new();
        let previous_level = category.category_level;

        let requested_parent = request.parent_category_id.clone();
        // Parent lookup, cycle detection, subtree height, the delete guard, and
        // the descendant level shift all read one loaded tree instead of one
        // repository round trip per ancestor or child.
        let tree = if requested_parent.is_some()
            || request.category_level.is_some()
            || request.status.as_deref() == Some("deleted")
        {
            Some(self.load_all_categories(context).await?)
        } else {
            None
        };

        let mut derived_level = None;
        if let Some(parent_id) = requested_parent.as_deref() {
            if parent_id == request.category_id {
                return Err(AppstoreServiceError::ValidationFailed(
                    "A category cannot be its own parent".to_string(),
                ));
            }
            let categories = tree.as_deref().unwrap_or(&[]);
            let parent = categories
                .iter()
                .find(|candidate| candidate.id.as_str() == parent_id)
                .ok_or_else(|| {
                    AppstoreServiceError::ValidationFailed(format!(
                        "Parent category not found: {parent_id}"
                    ))
                })?;

            if category_is_descendant_of(categories, parent_id, category_id.as_str()) {
                return Err(AppstoreServiceError::ValidationFailed(
                    "A category cannot be moved below its own descendant".to_string(),
                ));
            }

            let subtree_height = category_subtree_height(category_id.as_str(), categories);
            if parent.category_level + subtree_height > CATEGORY_MAX_DEPTH {
                return Err(AppstoreServiceError::ValidationFailed(format!(
                    "Category subtree cannot exceed {CATEGORY_MAX_DEPTH} levels"
                )));
            }

            derived_level = Some(
                derive_category_level(Some(parent.category_level), request.category_level)
                    .map_err(AppstoreServiceError::ValidationFailed)?,
            );
        }

        if let Some(parent_id) = requested_parent {
            category.parent_category_id = Some(parent_id);
            updated_fields.push("parent_category_id".to_string());
            if let Some(level) = derived_level {
                category.category_level = level;
                updated_fields.push("category_level".to_string());
            }
        } else if let Some(level) = request.category_level {
            let categories = tree.as_deref().unwrap_or(&[]);
            let parent_level = category
                .parent_category_id
                .as_deref()
                .and_then(|parent_id| {
                    categories
                        .iter()
                        .find(|candidate| candidate.id.as_str() == parent_id)
                })
                .map(|parent| parent.category_level);
            category.category_level = derive_category_level(parent_level, Some(level))
                .map_err(AppstoreServiceError::ValidationFailed)?;
            updated_fields.push("category_level".to_string());
        }

        if let Some(order) = request.sort_order {
            category.sort_order = order;
            updated_fields.push("sort_order".to_string());
        }

        if let Some(icon) = request.icon_media_resource_id {
            category.icon_media_resource_id = Some(icon);
            updated_fields.push("icon_media_resource_id".to_string());
        }

        if let Some(status_str) = request.status {
            let status = CategoryStatus::from_str(&status_str).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid category status: {}",
                    status_str
                ))
            })?;
            // Soft-deleting a parent before its children turns each child into
            // an orphan the cascade can only render as a root row.
            if status == CategoryStatus::Deleted {
                let categories = tree.as_deref().unwrap_or(&[]);
                if category_has_children(categories, category_id.as_str()) {
                    return Err(AppstoreServiceError::Conflict(
                        "Category still has child categories; move or delete them first"
                            .to_string(),
                    ));
                }
            }
            category.status = status;
            updated_fields.push("status".to_string());
        }

        if !updated_fields.is_empty() {
            category.updated_at = Utc::now();
            self.repository.update_category(context, &category).await?;
        }

        // A re-parent or an explicit root level change moves the whole subtree;
        // keep every descendant's stored level aligned with its structural
        // depth instead of leaving grandchildren on the old level.
        let level_delta = category.category_level - previous_level;
        if level_delta != 0 {
            if let Some(categories) = tree.as_deref() {
                let levels = category_descendant_levels(
                    categories,
                    category_id.as_str(),
                    category.category_level,
                );
                self.repository
                    .update_category_levels(context, &levels)
                    .await?;
            }
        }

        let mut localizations = Vec::new();
        if let Some(loc_inputs) = request.localizations {
            for loc_input in loc_inputs {
                let loc = CategoryLocalization {
                    id: Uuid::new_v4().to_string(),
                    tenant_id: context.tenant_id.clone(),
                    category_id: category_id.clone(),
                    locale: loc_input.locale,
                    display_name: loc_input.display_name,
                    description: loc_input.description,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                };
                self.repository
                    .upsert_category_localization(context, &loc)
                    .await?;
                localizations.push(loc);
            }
        } else {
            localizations = self
                .repository
                .find_category_localizations(context, &category_id)
                .await?;
        }

        Ok(CategoryUpdateResult::updated(
            "appstore.catalog.categories.update",
            category,
            localizations,
        ))
    }

    async fn collections_list(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionsListRequest,
    ) -> AppstoreServiceResult<CollectionsListResult> {
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let mut cursor = request.cursor.clone();
        let mut has_more = false;
        let mut result_collections: Vec<CollectionWithItems> = Vec::new();
        loop {
            let batch = self
                .repository
                .find_collections(context, cursor.as_deref(), limit + 1)
                .await?;
            let raw_len = batch.len();
            let next_raw_cursor = batch
                .last()
                .map(|collection| collection.id.as_str().to_string());
            for collection in batch.into_iter().filter(collection_is_public) {
                let localizations = self
                    .repository
                    .find_collection_localizations(context, &collection.id)
                    .await?;
                let items = self
                    .repository
                    .find_collection_items(context, &collection.id)
                    .await?;
                let had_items = !items.is_empty();
                let items = self.filter_visible_collection_items(context, items).await?;
                // A shelf whose every member is hidden must not surface as an
                // empty shelf: its title itself could leak the curation.
                if had_items && items.is_empty() {
                    continue;
                }
                result_collections.push(CollectionWithItems {
                    collection,
                    localizations,
                    items,
                });
                if result_collections.len() > limit as usize {
                    break;
                }
            }
            if result_collections.len() > limit as usize {
                result_collections.truncate(limit as usize);
                has_more = true;
                break;
            }
            if raw_len <= limit as usize {
                break;
            }
            cursor = next_raw_cursor;
            if cursor.is_none() {
                break;
            }
        }
        let next_cursor = if has_more {
            result_collections
                .last()
                .map(|collection| collection.collection.id.as_str().to_string())
        } else {
            None
        };

        Ok(CollectionsListResult::new(
            "appstore.catalog.collections.list",
            result_collections,
            next_cursor,
            has_more,
        ))
    }

    async fn collection_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionRetrieveRequest,
    ) -> AppstoreServiceResult<CollectionRetrieveResult> {
        let collection_id = CollectionId::new(&request.collection_id);
        let collection = self
            .repository
            .find_collection_by_id(context, &collection_id)
            .await?;

        match collection {
            Some(collection) if collection_is_public(&collection) => {
                let localizations = self
                    .repository
                    .find_collection_localizations(context, &collection_id)
                    .await?;
                let items = self
                    .repository
                    .find_collection_items(context, &collection_id)
                    .await?;
                let had_items = !items.is_empty();
                let items = self.filter_visible_collection_items(context, items).await?;
                if had_items && items.is_empty() {
                    return Ok(CollectionRetrieveResult::not_found(
                        "appstore.catalog.collections.retrieve",
                    ));
                }
                Ok(CollectionRetrieveResult::found(
                    "appstore.catalog.collections.retrieve",
                    CollectionWithItems {
                        collection,
                        localizations,
                        items,
                    },
                ))
            }
            _ => Ok(CollectionRetrieveResult::not_found(
                "appstore.catalog.collections.retrieve",
            )),
        }
    }

    async fn collection_create(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionCreateRequest,
    ) -> AppstoreServiceResult<CollectionCreateResult> {
        require_scope(context, "appstore.catalog.admin")?;
        if request.collection_code.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Collection code is required".to_string(),
            ));
        }

        let existing = self
            .repository
            .find_collection_by_code(context, &request.collection_code)
            .await?;
        if existing.is_some() {
            return Err(AppstoreServiceError::AlreadyExists(format!(
                "Collection code already exists: {}",
                request.collection_code
            )));
        }

        let collection_type =
            CollectionType::from_str(&request.collection_type).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid collection type: {}",
                    request.collection_type
                ))
            })?;

        let audience_scope = AudienceScope::from_str(&request.audience_scope).ok_or_else(|| {
            AppstoreServiceError::ValidationFailed(format!(
                "Invalid audience scope: {}",
                request.audience_scope
            ))
        })?;

        let now = Utc::now();
        let collection_id = CollectionId::new(Uuid::new_v4().to_string());

        let starts_at = request.starts_at.as_deref().and_then(|s| s.parse().ok());
        let ends_at = request.ends_at.as_deref().and_then(|s| s.parse().ok());

        let collection = CatalogCollection {
            id: collection_id.clone(),
            tenant_id: context.tenant_id.clone(),
            collection_code: request.collection_code,
            collection_type,
            status: CollectionStatus::Draft,
            audience_scope,
            sort_order: request.sort_order.unwrap_or(0),
            cover_media_resource_id: request.cover_media_resource_id,
            starts_at,
            ends_at,
            created_at: now,
            updated_at: now,
        };

        self.repository
            .insert_collection(context, &collection)
            .await?;

        let mut localizations = Vec::new();
        for loc_input in request.localizations {
            let loc = CatalogCollectionLocalization {
                id: Uuid::new_v4().to_string(),
                tenant_id: context.tenant_id.clone(),
                collection_id: collection_id.clone(),
                locale: loc_input.locale,
                display_name: loc_input.display_name,
                description: loc_input.description,
                created_at: now,
                updated_at: now,
            };
            self.repository
                .upsert_collection_localization(context, &loc)
                .await?;
            localizations.push(loc);
        }

        Ok(CollectionCreateResult::created(
            "appstore.catalog.collections.create",
            collection,
            localizations,
        ))
    }

    async fn collection_update(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionUpdateRequest,
    ) -> AppstoreServiceResult<CollectionUpdateResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let collection_id = CollectionId::new(&request.collection_id);

        let mut collection = self
            .repository
            .find_collection_by_id(context, &collection_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Collection not found: {}",
                    request.collection_id
                ))
            })?;

        let mut updated_fields = Vec::new();

        if let Some(type_str) = request.collection_type {
            let collection_type = CollectionType::from_str(&type_str).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid collection type: {}",
                    type_str
                ))
            })?;
            collection.collection_type = collection_type;
            updated_fields.push("collection_type".to_string());
        }

        if let Some(scope_str) = request.audience_scope {
            let audience_scope = AudienceScope::from_str(&scope_str).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid audience scope: {}",
                    scope_str
                ))
            })?;
            collection.audience_scope = audience_scope;
            updated_fields.push("audience_scope".to_string());
        }

        if let Some(order) = request.sort_order {
            collection.sort_order = order;
            updated_fields.push("sort_order".to_string());
        }

        if let Some(cover) = request.cover_media_resource_id {
            collection.cover_media_resource_id = Some(cover);
            updated_fields.push("cover_media_resource_id".to_string());
        }

        if let Some(starts) = request.starts_at {
            collection.starts_at = starts.parse().ok();
            updated_fields.push("starts_at".to_string());
        }

        if let Some(ends) = request.ends_at {
            collection.ends_at = ends.parse().ok();
            updated_fields.push("ends_at".to_string());
        }

        if let Some(status_str) = request.status {
            let status = CollectionStatus::from_str(&status_str).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid collection status: {}",
                    status_str
                ))
            })?;
            collection.status = status;
            updated_fields.push("status".to_string());
        }

        if !updated_fields.is_empty() {
            collection.updated_at = Utc::now();
            self.repository
                .update_collection(context, &collection)
                .await?;
        }

        let mut localizations = Vec::new();
        if let Some(loc_inputs) = request.localizations {
            for loc_input in loc_inputs {
                let loc = CatalogCollectionLocalization {
                    id: Uuid::new_v4().to_string(),
                    tenant_id: context.tenant_id.clone(),
                    collection_id: collection_id.clone(),
                    locale: loc_input.locale,
                    display_name: loc_input.display_name,
                    description: loc_input.description,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                };
                self.repository
                    .upsert_collection_localization(context, &loc)
                    .await?;
                localizations.push(loc);
            }
        } else {
            localizations = self
                .repository
                .find_collection_localizations(context, &collection_id)
                .await?;
        }

        Ok(CollectionUpdateResult::updated(
            "appstore.catalog.collections.update",
            collection,
            localizations,
        ))
    }

    async fn collection_items_upsert(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionItemsUpsertRequest,
    ) -> AppstoreServiceResult<CollectionItemsUpsertResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let collection_id = CollectionId::new(&request.collection_id);

        let _collection = self
            .repository
            .find_collection_by_id(context, &collection_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Collection not found: {}",
                    request.collection_id
                ))
            })?;

        let now = Utc::now();
        let items: Vec<CatalogCollectionItem> = request
            .items
            .into_iter()
            .enumerate()
            .map(|(index, item_input)| {
                let starts_at = item_input.starts_at.as_deref().and_then(|s| s.parse().ok());
                let ends_at = item_input.ends_at.as_deref().and_then(|s| s.parse().ok());
                CatalogCollectionItem {
                    id: Uuid::new_v4().to_string(),
                    tenant_id: context.tenant_id.clone(),
                    collection_id: collection_id.clone(),
                    listing_id: item_input.listing_id,
                    sort_order: item_input.sort_order.unwrap_or(index as i32),
                    highlight: item_input
                        .highlight
                        .unwrap_or(serde_json::Value::Object(serde_json::Map::new())),
                    starts_at,
                    ends_at,
                    created_at: now,
                }
            })
            .collect();

        self.repository
            .replace_collection_items(context, &collection_id, &items)
            .await?;

        Ok(CollectionItemsUpsertResult::upserted(
            "appstore.catalog.collections.items.update",
            items,
        ))
    }

    async fn featured_list(
        &self,
        context: &AppstoreRequestContext,
        _request: FeaturedListRequest,
    ) -> AppstoreServiceResult<FeaturedListResult> {
        let now = Utc::now();
        let slots: Vec<CatalogFeaturedSlot> = self
            .repository
            .find_featured_slots(context)
            .await?
            .into_iter()
            .filter(|slot| featured_slot_is_public(slot, now))
            .collect();
        // A placement must point at a listing this viewer can actually see;
        // otherwise the slot leaks the id/title of a role-hidden listing.
        let visible_ids = self
            .visible_listing_ids(context, slots.iter().map(|slot| slot.listing_id.clone()))
            .await;
        let slots = slots
            .into_iter()
            .filter(|slot| visible_ids.contains(&slot.listing_id))
            .collect();

        Ok(FeaturedListResult::new(
            "appstore.catalog.featured.list",
            slots,
        ))
    }

    async fn admin_categories_list(
        &self,
        context: &AppstoreRequestContext,
        request: CategoriesListRequest,
    ) -> AppstoreServiceResult<CategoriesListResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let categories = self
            .repository
            .find_category_children(
                context,
                request.parent_category_id.as_deref(),
                request.root_only,
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = categories.len() > limit as usize;
        let categories: Vec<Category> = categories.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            categories
                .last()
                .map(|category| format!("{}:{}", category.sort_order, category.id.as_str()))
        } else {
            None
        };

        let category_ids: Vec<CategoryId> = categories
            .iter()
            .map(|category| category.id.clone())
            .collect();
        let mut localizations_by_id = self
            .repository
            .find_category_localizations_for_ids(context, &category_ids)
            .await?;
        let result_categories = categories
            .into_iter()
            .map(|category| {
                let localizations = localizations_by_id.remove(&category.id).unwrap_or_default();
                CategoryWithLocalizations {
                    category,
                    localizations,
                }
            })
            .collect();

        Ok(CategoriesListResult::new(
            "appstore.catalog.admin.categories.list",
            result_categories,
            next_cursor,
            has_more,
        ))
    }

    async fn admin_collections_list(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionsListRequest,
    ) -> AppstoreServiceResult<CollectionsListResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let collections = self
            .repository
            .find_collections(context, request.cursor.as_deref(), limit + 1)
            .await?;

        let has_more = collections.len() > limit as usize;
        let collections: Vec<CatalogCollection> =
            collections.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            collections.last().map(|c| c.id.as_str().to_string())
        } else {
            None
        };

        let mut result_collections = Vec::new();
        for collection in collections {
            let localizations = self
                .repository
                .find_collection_localizations(context, &collection.id)
                .await?;
            let items = self
                .repository
                .find_collection_items(context, &collection.id)
                .await?;
            result_collections.push(CollectionWithItems {
                collection,
                localizations,
                items,
            });
        }

        Ok(CollectionsListResult::new(
            "appstore.catalog.admin.collections.list",
            result_collections,
            next_cursor,
            has_more,
        ))
    }

    async fn admin_featured_list(
        &self,
        context: &AppstoreRequestContext,
        _request: FeaturedListRequest,
    ) -> AppstoreServiceResult<FeaturedListResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let slots = self.repository.find_featured_slots(context).await?;

        Ok(FeaturedListResult::new(
            "appstore.catalog.admin.featured.list",
            slots,
        ))
    }

    async fn admin_public_categories_list(
        &self,
        context: &AppstoreRequestContext,
        request: CategoriesListRequest,
    ) -> AppstoreServiceResult<CategoriesListResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let public_ctx = context.with_organization_scope("0");
        let keyword = request
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let categories = self
            .repository
            .find_public_category_children(
                &public_ctx,
                request.parent_category_id.as_deref(),
                request.root_only,
                keyword,
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;
        let has_more = categories.len() > limit as usize;
        let categories: Vec<Category> = categories.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            categories
                .last()
                .map(|category| format!("{}:{}", category.sort_order, category.id.as_str()))
        } else {
            None
        };
        let category_ids: Vec<CategoryId> = categories
            .iter()
            .map(|category| category.id.clone())
            .collect();
        let mut localizations_by_id = self
            .repository
            .find_category_localizations_for_ids(&public_ctx, &category_ids)
            .await?;
        let result_categories = categories
            .into_iter()
            .map(|category| {
                let localizations = localizations_by_id.remove(&category.id).unwrap_or_default();
                CategoryWithLocalizations {
                    category,
                    localizations,
                }
            })
            .collect();
        Ok(CategoriesListResult::new(
            "appstore.catalog.admin.categories.public.list",
            result_categories,
            next_cursor,
            has_more,
        ))
    }

    async fn import_public_category(
        &self,
        context: &AppstoreRequestContext,
        request: PublicCategoryImportRequest,
    ) -> AppstoreServiceResult<CategoryCreateResult> {
        require_scope(context, "appstore.catalog.admin")?;
        context.require_organization_scope()?;
        let category_code = request.category_code.trim();
        if category_code.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "categoryCode is required".to_string(),
            ));
        }
        let public_ctx = context.with_organization_scope("0");
        let target = self
            .repository
            .find_category_by_code(&public_ctx, category_code)
            .await?
            .filter(|category| category.status == CategoryStatus::Active)
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "public category not found: {category_code}"
                ))
            })?;
        let mut chain: Vec<Category> = vec![target];
        let mut cursor = chain[0].clone();
        let mut guard = 0usize;
        while let Some(parent_id) = cursor.parent_category_id.as_deref() {
            guard += 1;
            if guard > 16 {
                return Err(AppstoreServiceError::InvalidState(
                    "public category ancestor chain is cyclic or too deep".to_string(),
                ));
            }
            let parent = self
                .repository
                .find_category_by_id(&public_ctx, &CategoryId::new(parent_id))
                .await?
                .filter(|category| category.status != CategoryStatus::Deleted)
                .ok_or_else(|| {
                    AppstoreServiceError::InvalidState(
                        "public category parent is missing from the public market".to_string(),
                    )
                })?;
            chain.push(parent.clone());
            cursor = parent;
        }
        chain.reverse();
        let now = Utc::now();
        let mut mapped_parent_id: Option<String> = None;
        let mut created_category: Option<Category> = None;
        let mut created_localizations: Vec<CategoryLocalization> = Vec::new();
        for source in chain {
            if self
                .repository
                .find_category_by_code(context, &source.category_code)
                .await?
                .is_some()
            {
                return Err(AppstoreServiceError::AlreadyExists(format!(
                    "category code already exists in this organization: {}",
                    source.category_code
                )));
            }
            let clone = Category {
                id: CategoryId::new(Uuid::new_v4().to_string()),
                tenant_id: context.tenant_id.clone(),
                category_code: source.category_code.clone(),
                parent_category_id: mapped_parent_id.clone(),
                category_level: source.category_level,
                status: source.status,
                sort_order: source.sort_order,
                icon_media_resource_id: source.icon_media_resource_id.clone(),
                created_at: now,
                updated_at: now,
            };
            self.repository.insert_category(context, &clone).await?;
            let source_localizations = self
                .repository
                .find_category_localizations(&public_ctx, &source.id)
                .await?;
            let mut clone_localizations = Vec::new();
            for source_loc in source_localizations {
                let loc = CategoryLocalization {
                    id: Uuid::new_v4().to_string(),
                    tenant_id: context.tenant_id.clone(),
                    category_id: clone.id.clone(),
                    locale: source_loc.locale,
                    display_name: source_loc.display_name,
                    description: source_loc.description,
                    created_at: now,
                    updated_at: now,
                };
                self.repository
                    .upsert_category_localization(context, &loc)
                    .await?;
                clone_localizations.push(loc);
            }
            mapped_parent_id = Some(clone.id.0.clone());
            created_category = Some(clone);
            created_localizations = clone_localizations;
        }
        let category = created_category.ok_or_else(|| {
            AppstoreServiceError::NotFound(format!("public category not found: {category_code}"))
        })?;
        Ok(CategoryCreateResult::created(
            "appstore.catalog.categories.public.import",
            category,
            created_localizations,
        ))
    }

    async fn admin_public_collections_list(
        &self,
        context: &AppstoreRequestContext,
        request: CollectionsListRequest,
    ) -> AppstoreServiceResult<CollectionsListResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let keyword = request
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let public_ctx = context.with_organization_scope("0");
        let collections = self
            .repository
            .find_public_collections(&public_ctx, keyword, request.cursor.as_deref(), limit + 1)
            .await?;
        let has_more = collections.len() > limit as usize;
        let collections: Vec<CatalogCollection> =
            collections.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            collections.last().map(|c| c.id.as_str().to_string())
        } else {
            None
        };
        let mut result_collections = Vec::new();
        for collection in collections {
            let localizations = self
                .repository
                .find_collection_localizations(&public_ctx, &collection.id)
                .await?;
            let items = self
                .repository
                .find_collection_items(&public_ctx, &collection.id)
                .await?;
            result_collections.push(CollectionWithItems {
                collection,
                localizations,
                items,
            });
        }
        Ok(CollectionsListResult::new(
            "appstore.catalog.admin.collections.public.list",
            result_collections,
            next_cursor,
            has_more,
        ))
    }

    async fn import_public_collection(
        &self,
        context: &AppstoreRequestContext,
        request: PublicCollectionImportRequest,
    ) -> AppstoreServiceResult<CollectionCreateResult> {
        require_scope(context, "appstore.catalog.admin")?;
        context.require_organization_scope()?;
        let collection_code = request.collection_code.trim();
        if collection_code.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "collectionCode is required".to_string(),
            ));
        }
        let public_ctx = context.with_organization_scope("0");
        let source = self
            .repository
            .find_collection_by_code(&public_ctx, collection_code)
            .await?
            .filter(|collection| collection.status != CollectionStatus::Archived)
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "public collection not found: {collection_code}"
                ))
            })?;
        if self
            .repository
            .find_collection_by_code(context, collection_code)
            .await?
            .is_some()
        {
            return Err(AppstoreServiceError::AlreadyExists(format!(
                "collection code already exists in this organization: {collection_code}"
            )));
        }
        let now = Utc::now();
        let new_id = CollectionId::new(Uuid::new_v4().to_string());
        let clone = CatalogCollection {
            id: new_id.clone(),
            tenant_id: context.tenant_id.clone(),
            collection_code: source.collection_code.clone(),
            collection_type: source.collection_type.clone(),
            status: source.status.clone(),
            audience_scope: source.audience_scope.clone(),
            sort_order: source.sort_order,
            cover_media_resource_id: source.cover_media_resource_id.clone(),
            starts_at: source.starts_at,
            ends_at: source.ends_at,
            created_at: now,
            updated_at: now,
        };
        self.repository.insert_collection(context, &clone).await?;
        let source_localizations = self
            .repository
            .find_collection_localizations(&public_ctx, &source.id)
            .await?;
        let mut localizations = Vec::new();
        for source_loc in source_localizations {
            let loc = CatalogCollectionLocalization {
                id: Uuid::new_v4().to_string(),
                tenant_id: context.tenant_id.clone(),
                collection_id: new_id.clone(),
                locale: source_loc.locale,
                display_name: source_loc.display_name,
                description: source_loc.description,
                created_at: now,
                updated_at: now,
            };
            self.repository
                .upsert_collection_localization(context, &loc)
                .await?;
            localizations.push(loc);
        }
        let source_items = self
            .repository
            .find_collection_items(&public_ctx, &source.id)
            .await?;
        let mut items = Vec::new();
        for source_item in source_items {
            let listing_id = self
                .repository
                .resolve_or_clone_org_listing(context, &source_item.listing_id)
                .await?;
            items.push(CatalogCollectionItem {
                id: Uuid::new_v4().to_string(),
                tenant_id: context.tenant_id.clone(),
                collection_id: new_id.clone(),
                listing_id,
                sort_order: source_item.sort_order,
                highlight: source_item.highlight,
                starts_at: source_item.starts_at,
                ends_at: source_item.ends_at,
                created_at: now,
            });
        }
        if !items.is_empty() {
            self.repository
                .replace_collection_items(context, &new_id, &items)
                .await?;
        }
        Ok(CollectionCreateResult::created(
            "appstore.catalog.collections.public.import",
            clone,
            localizations,
        ))
    }

    async fn admin_public_featured_list(
        &self,
        context: &AppstoreRequestContext,
        request: FeaturedListRequest,
    ) -> AppstoreServiceResult<FeaturedListResult> {
        require_scope(context, "appstore.catalog.admin")?;
        let keyword = request
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let public_ctx = context.with_organization_scope("0");
        let slots = self
            .repository
            .find_public_featured_slots(&public_ctx, keyword)
            .await?;
        Ok(FeaturedListResult::new(
            "appstore.catalog.admin.featured.public.list",
            slots,
        ))
    }

    async fn import_public_featured_slot(
        &self,
        context: &AppstoreRequestContext,
        request: PublicFeaturedSlotImportRequest,
    ) -> AppstoreServiceResult<FeaturedUpsertResult> {
        require_scope(context, "appstore.catalog.admin")?;
        context.require_organization_scope()?;
        let slot_code = request.slot_code.trim();
        if slot_code.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "slotCode is required".to_string(),
            ));
        }
        let public_ctx = context.with_organization_scope("0");
        let source = self
            .repository
            .find_featured_slot_by_code(&public_ctx, slot_code)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "public featured slot not found: {slot_code}"
                ))
            })?;
        if self
            .repository
            .featured_slot_code_exists(context, slot_code)
            .await?
        {
            return Err(AppstoreServiceError::AlreadyExists(format!(
                "featured slot code already exists in this organization: {slot_code}"
            )));
        }
        let listing_id = self
            .repository
            .resolve_or_clone_org_listing(context, &source.listing_id)
            .await?;
        let now = Utc::now();
        let clone = CatalogFeaturedSlot {
            id: FeaturedSlotId::new(Uuid::new_v4().to_string()),
            tenant_id: context.tenant_id.clone(),
            slot_code: source.slot_code.clone(),
            listing_id,
            status: source.status.clone(),
            audience_scope: source.audience_scope.clone(),
            platform_scope: source.platform_scope.clone(),
            region_scope: source.region_scope.clone(),
            starts_at: source.starts_at,
            ends_at: source.ends_at,
            created_at: now,
            updated_at: now,
        };
        self.repository
            .upsert_featured_slot(context, &clone)
            .await?;
        Ok(FeaturedUpsertResult::upserted(
            "appstore.catalog.featured.public.import",
            clone,
        ))
    }

    async fn featured_upsert(
        &self,
        context: &AppstoreRequestContext,
        request: FeaturedUpsertRequest,
    ) -> AppstoreServiceResult<FeaturedUpsertResult> {
        require_scope(context, "appstore.catalog.admin")?;
        if request.slot_code.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Slot code is required".to_string(),
            ));
        }

        if request.listing_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Listing ID is required".to_string(),
            ));
        }

        let audience_scope = AudienceScope::from_str(&request.audience_scope).ok_or_else(|| {
            AppstoreServiceError::ValidationFailed(format!(
                "Invalid audience scope: {}",
                request.audience_scope
            ))
        })?;

        let platform_scope = request
            .platform_scope
            .as_deref()
            .and_then(PlatformScope::from_str)
            .unwrap_or(PlatformScope::All);

        let starts_at = request.starts_at.parse().map_err(|_| {
            AppstoreServiceError::ValidationFailed("Invalid starts_at format".to_string())
        })?;
        let ends_at = request.ends_at.parse().map_err(|_| {
            AppstoreServiceError::ValidationFailed("Invalid ends_at format".to_string())
        })?;

        let now = Utc::now();
        let existing = self
            .repository
            .find_featured_slot_by_code(context, &request.slot_code)
            .await?;

        let slot_id = existing
            .as_ref()
            .map(|s| s.id.clone())
            .unwrap_or_else(|| FeaturedSlotId::new(Uuid::new_v4().to_string()));
        let existing_created_at = existing.as_ref().map(|s| s.created_at);

        let slot = CatalogFeaturedSlot {
            id: slot_id,
            tenant_id: context.tenant_id.clone(),
            slot_code: request.slot_code,
            listing_id: request.listing_id,
            status: FeaturedSlotStatus::Active,
            audience_scope,
            platform_scope,
            region_scope: request.region_scope.unwrap_or_default(),
            starts_at,
            ends_at,
            created_at: existing_created_at.unwrap_or(now),
            updated_at: now,
        };

        self.repository.upsert_featured_slot(context, &slot).await?;

        Ok(FeaturedUpsertResult::upserted(
            "appstore.catalog.featured.update",
            slot,
        ))
    }

    async fn charts_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: ChartsRetrieveRequest,
    ) -> AppstoreServiceResult<ChartsRetrieveResult> {
        let locale = request.locale.as_deref().unwrap_or("en-US");
        let platform_scope = request.platform_scope.as_deref().unwrap_or("ALL");

        let chart = if let Some(date) = request.snapshot_date.as_deref() {
            self.repository
                .find_chart_snapshot(context, &request.chart_code, date, locale, platform_scope)
                .await?
        } else {
            self.repository
                .find_latest_chart_snapshot(context, &request.chart_code, locale, platform_scope)
                .await?
        };

        match chart {
            Some(mut chart) => {
                // Chart snapshots are generated offline and can outlive a
                // listing's visibility; re-check the storefront gate at read
                // time so delisted/suspended apps drop out of public rankings.
                let visible = self
                    .visible_listing_ids(context, chart_ranking_listing_ids(&chart.ranking))
                    .await;
                chart.ranking = filter_chart_ranking(&chart.ranking, &visible);
                Ok(ChartsRetrieveResult::found(
                    "appstore.catalog.charts.retrieve",
                    chart,
                ))
            }
            None => Ok(ChartsRetrieveResult::not_found(
                "appstore.catalog.charts.retrieve",
            )),
        }
    }

    async fn listings_search(
        &self,
        context: &AppstoreRequestContext,
        request: ListingsSearchRequest,
    ) -> AppstoreServiceResult<ListingsSearchResult> {
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        if let Some(ids) = request.ids.as_deref() {
            if ids.len() > 100 {
                return Err(AppstoreServiceError::ValidationFailed(
                    "ids filter exceeds the maximum of 100 entries".to_string(),
                ));
            }
        }

        let role_restricted = self.repository.listing_role_policy_enabled(context).await?;
        // Federated search returns an unfiltered id page; with role restriction
        // on, the SQL path is the only one that filters before LIMIT/cursors.
        let federated_input = if role_restricted {
            None
        } else {
            match (&self.search_federation, request.query.as_deref()) {
                (Some(port), Some(query)) => Some((port, query)),
                _ => None,
            }
        };
        let mut listings = if let Some((port, query)) = federated_input {
            let trimmed = query.trim();
            if trimmed.is_empty() {
                Vec::new()
            } else {
                match port
                    .resolve_listing_ids(
                        &context.tenant_id,
                        trimmed,
                        request.category_id.as_deref(),
                        limit + 1,
                    )
                    .await
                {
                    Ok(listing_ids) if !listing_ids.is_empty() => {
                        let mut hydrated = self
                            .repository
                            .find_listings_by_ids(context, &listing_ids, None)
                            .await?;
                        let order: std::collections::HashMap<&str, usize> = listing_ids
                            .iter()
                            .enumerate()
                            .map(|(index, id)| (id.as_str(), index))
                            .collect();
                        hydrated.sort_by_key(|listing| {
                            order
                                .get(listing.id.as_str())
                                .copied()
                                .unwrap_or(usize::MAX)
                        });
                        hydrated
                    }
                    Ok(_) => Vec::new(),
                    Err(error) => {
                        tracing::warn!(
                            "federated search unavailable, falling back to SQL: {error}"
                        );
                        self.repository
                            .search_listings(
                                context,
                                request.query.as_deref(),
                                request.category_id.as_deref(),
                                request.cursor.as_deref(),
                                limit + 1,
                                request.ids.as_deref(),
                            )
                            .await?
                    }
                }
            }
        } else {
            self.repository
                .search_listings(
                    context,
                    request.query.as_deref(),
                    request.category_id.as_deref(),
                    request.cursor.as_deref(),
                    limit + 1,
                    request.ids.as_deref(),
                )
                .await?
        };

        if listings.is_empty()
            && request
                .query
                .as_deref()
                .map(str::trim)
                .is_some_and(|value| !value.is_empty())
            && self.search_federation.is_some()
            && !role_restricted
        {
            listings = self
                .repository
                .search_listings(
                    context,
                    request.query.as_deref(),
                    request.category_id.as_deref(),
                    request.cursor.as_deref(),
                    limit + 1,
                    request.ids.as_deref(),
                )
                .await?;
        }

        let has_more = listings.len() > limit as usize;
        let listings: Vec<ListingSummary> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|l| l.id.clone())
        } else {
            None
        };

        Ok(ListingsSearchResult::new(
            "appstore.catalog.listings.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn metrics_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: MetricsRetrieveRequest,
    ) -> AppstoreServiceResult<MetricsRetrieveResult> {
        if request.listing_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Listing ID is required".to_string(),
            ));
        }

        let metrics = self
            .repository
            .find_metric_snapshots(
                context,
                &request.listing_id,
                request.start_date.as_deref(),
                request.end_date.as_deref(),
            )
            .await?;

        Ok(MetricsRetrieveResult::new(
            "appstore.metrics.listings.retrieve",
            metrics,
        ))
    }

    async fn public_featured_list(
        &self,
        context: &AppstoreRequestContext,
        request: PublicFeaturedListRequest,
    ) -> AppstoreServiceResult<PublicFeaturedListResult> {
        let all_slots = self.repository.find_featured_slots(context).await?;

        let now = Utc::now();
        let filtered: Vec<CatalogFeaturedSlot> = all_slots
            .into_iter()
            .filter(|slot| {
                slot.status == FeaturedSlotStatus::Active
                    && slot.audience_scope == AudienceScope::Public
                    && slot.starts_at <= now
                    && slot.ends_at >= now
            })
            .collect();

        let limit = request.page_size.unwrap_or(20).clamp(1, 200) as usize;
        // Public featured placements must point at storefront-visible
        // listings: a slot for a draft/suspended app would leak its id.
        let slot_visible_ids = self
            .visible_listing_ids(context, filtered.iter().map(|slot| slot.listing_id.clone()))
            .await;
        let slots: Vec<CatalogFeaturedSlot> = filtered
            .into_iter()
            .filter(|slot| slot_visible_ids.contains(&slot.listing_id))
            .take(limit)
            .collect();

        Ok(PublicFeaturedListResult::new(
            "appstore.catalog.public.featured.list",
            slots,
        ))
    }

    async fn recommendations_list(
        &self,
        context: &AppstoreRequestContext,
        request: RecommendationsListRequest,
    ) -> AppstoreServiceResult<RecommendationsListResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let locale = request.locale.as_deref().unwrap_or("en-US");
        let platform_scope = request
            .platform
            .as_deref()
            .and_then(PlatformScope::from_str)
            .unwrap_or(PlatformScope::All);
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);

        let chart = self
            .repository
            .find_latest_chart_snapshot(context, "top", locale, platform_scope.as_str())
            .await?;
        let chart_ids = chart
            .as_ref()
            .map(|snapshot| listing_ids_from_chart_ranking(&snapshot.ranking))
            .unwrap_or_default();

        let now = Utc::now();
        let featured_slots: Vec<CatalogFeaturedSlot> = self
            .repository
            .find_featured_slots(context)
            .await?
            .into_iter()
            .filter(|slot| {
                slot.status == FeaturedSlotStatus::Active
                    && slot.starts_at <= now
                    && slot.ends_at >= now
                    && (slot.platform_scope == PlatformScope::All
                        || slot.platform_scope == platform_scope)
            })
            .collect();

        let merged_ids = merge_recommendation_listing_ids(&featured_slots, &chart_ids);
        // Hide role-restricted ids before paginating: the page size, cursor and
        // hasMore must describe the filtered collection, not the raw ranking.
        let visible_ids = self
            .visible_listing_ids(context, merged_ids.iter().cloned())
            .await;
        let merged_ids: Vec<String> = merged_ids
            .into_iter()
            .filter(|id| visible_ids.contains(id))
            .collect();
        let (page_ids, next_cursor, has_more) =
            paginate_id_list(&merged_ids, request.cursor.as_deref(), limit);

        let listings = if page_ids.is_empty() {
            Vec::new()
        } else {
            let fetched = self
                .repository
                .find_listings_by_ids(context, &page_ids, Some(locale))
                .await?;
            order_listings_by_ids(fetched, &page_ids)
        };

        Ok(RecommendationsListResult::new(
            "appstore.catalog.recommendations.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn recently_updated_list(
        &self,
        context: &AppstoreRequestContext,
        request: RecentlyUpdatedListRequest,
    ) -> AppstoreServiceResult<RecentlyUpdatedListResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let listings = self
            .repository
            .find_recently_updated_listings(
                context,
                request.locale.as_deref(),
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = listings.len() > limit as usize;
        let listings: Vec<ListingSummary> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|listing| listing.id.clone())
        } else {
            None
        };

        Ok(RecentlyUpdatedListResult::new(
            "appstore.catalog.recentlyUpdated.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn events_list(
        &self,
        context: &AppstoreRequestContext,
        request: EventsListRequest,
    ) -> AppstoreServiceResult<EventsListResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let mut cursor = request.cursor.clone();
        let mut has_more = false;
        let mut events: Vec<CollectionWithItems> = Vec::new();
        loop {
            let batch = self
                .repository
                .find_event_collections(
                    context,
                    request.status.as_deref(),
                    cursor.as_deref(),
                    limit + 1,
                )
                .await?;
            let raw_len = batch.len();
            let next_raw_cursor = batch
                .last()
                .map(|collection| collection.id.as_str().to_string());
            for collection in batch {
                let localizations = self
                    .repository
                    .find_collection_localizations(context, &collection.id)
                    .await?;
                let items = self
                    .repository
                    .find_collection_items(context, &collection.id)
                    .await?;
                let had_items = !items.is_empty();
                let items = self.filter_visible_collection_items(context, items).await?;
                if had_items && items.is_empty() {
                    continue;
                }
                events.push(CollectionWithItems {
                    collection,
                    localizations,
                    items,
                });
                if events.len() > limit as usize {
                    break;
                }
            }
            if events.len() > limit as usize {
                events.truncate(limit as usize);
                has_more = true;
                break;
            }
            if raw_len <= limit as usize {
                break;
            }
            cursor = next_raw_cursor;
            if cursor.is_none() {
                break;
            }
        }
        let next_cursor = if has_more {
            events
                .last()
                .map(|collection| collection.collection.id.as_str().to_string())
        } else {
            None
        };

        Ok(EventsListResult::new(
            "appstore.catalog.events.list",
            events,
            next_cursor,
            has_more,
        ))
    }

    async fn event_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: EventRetrieveRequest,
    ) -> AppstoreServiceResult<EventRetrieveResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let collection_id = CollectionId::new(&request.event_id);
        let collection = self
            .repository
            .find_collection_by_id(context, &collection_id)
            .await?;

        match collection {
            Some(collection) if is_event_collection(&collection) => {
                let localizations = self
                    .repository
                    .find_collection_localizations(context, &collection_id)
                    .await?;
                let items = self
                    .repository
                    .find_collection_items(context, &collection_id)
                    .await?;
                let had_items = !items.is_empty();
                let items = self.filter_visible_collection_items(context, items).await?;
                if had_items && items.is_empty() {
                    return Ok(EventRetrieveResult::not_found(
                        "appstore.catalog.events.retrieve",
                    ));
                }
                Ok(EventRetrieveResult::found(
                    "appstore.catalog.events.retrieve",
                    CollectionWithItems {
                        collection,
                        localizations,
                        items,
                    },
                ))
            }
            _ => Ok(EventRetrieveResult::not_found(
                "appstore.catalog.events.retrieve",
            )),
        }
    }

    async fn search_suggestions_list(
        &self,
        context: &AppstoreRequestContext,
        request: SearchSuggestionsListRequest,
    ) -> AppstoreServiceResult<SearchSuggestionsListResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        if request.query.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Query parameter q is required".to_string(),
            ));
        }

        let limit = 10;
        let prefix = request.query.trim();
        let locale = request.locale.as_deref();

        let mut listing_suggestions = self
            .repository
            .find_listing_name_suggestions(context, prefix, locale, limit)
            .await?;
        let remaining = limit.saturating_sub(listing_suggestions.len() as i32);
        if remaining > 0 {
            let mut trending_suggestions = self
                .repository
                .find_trending_term_suggestions(context, prefix, locale, remaining)
                .await?;
            listing_suggestions.append(&mut trending_suggestions);
        }

        Ok(SearchSuggestionsListResult::new(
            "appstore.catalog.search.suggestions.list",
            listing_suggestions,
        ))
    }

    async fn search_trending_list(
        &self,
        context: &AppstoreRequestContext,
        request: SearchTrendingListRequest,
    ) -> AppstoreServiceResult<SearchTrendingListResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let terms = self
            .repository
            .find_trending_terms(context, request.locale.as_deref(), limit)
            .await?;

        Ok(SearchTrendingListResult::new(
            "appstore.catalog.search.trending.list",
            terms,
        ))
    }

    async fn search_history_list(
        &self,
        context: &AppstoreRequestContext,
        request: SearchHistoryListRequest,
    ) -> AppstoreServiceResult<SearchHistoryListResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let user_id = require_user_id(context)?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let entries = self
            .repository
            .find_search_history(context, &user_id, request.cursor.as_deref(), limit + 1)
            .await?;

        let has_more = entries.len() > limit as usize;
        let entries: Vec<SearchHistoryEntry> = entries.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            entries.last().map(|entry| entry.id.clone())
        } else {
            None
        };

        Ok(SearchHistoryListResult::new(
            "appstore.catalog.search.history.list",
            entries,
            next_cursor,
            has_more,
        ))
    }

    async fn search_history_upsert(
        &self,
        context: &AppstoreRequestContext,
        request: SearchHistoryUpsertRequest,
    ) -> AppstoreServiceResult<SearchHistoryUpsertResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let user_id = require_user_id(context)?;
        if request.query_text.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "query_text is required".to_string(),
            ));
        }

        let now = Utc::now();
        let entry = SearchHistoryEntry {
            id: Uuid::new_v4().to_string(),
            tenant_id: context.tenant_id.clone(),
            user_id,
            query_text: request.query_text,
            filters_json: request.filters_json.unwrap_or_else(|| "{}".to_string()),
            result_count: request.result_count.unwrap_or(0),
            created_at: now,
        };

        self.repository
            .insert_search_history(context, &entry)
            .await?;

        Ok(SearchHistoryUpsertResult::upserted(
            "appstore.catalog.search.history.update",
            entry,
        ))
    }

    async fn search_history_clear(
        &self,
        context: &AppstoreRequestContext,
        _request: SearchHistoryClearRequest,
    ) -> AppstoreServiceResult<SearchHistoryClearResult> {
        // Consumer catalog reads are surface-tier "consumer-authenticated/public" operations
        // (PERMISSION_STANDARD_SPEC §Surface Authorization Tiers): they MUST NOT be gated by
        // per-route OAuth-style scopes. Route layers decide public vs authenticated access;
        // ownership-gated history operations below require the authenticated user instead.

        let user_id = require_user_id(context)?;
        self.repository
            .clear_search_history(context, &user_id)
            .await?;

        Ok(SearchHistoryClearResult::cleared(
            "appstore.catalog.search.history.delete",
        ))
    }

    async fn analytics_publisher_overview_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsPublisherOverviewRequest,
    ) -> AppstoreServiceResult<AnalyticsPublisherOverviewResult> {
        require_scope(context, "appstore.analytics.publisher")?;
        let publisher_id = resolve_publisher_id(&self.repository, context).await?;
        let overview = self
            .repository
            .aggregate_publisher_metrics(
                context,
                &publisher_id,
                request.date_from.as_deref(),
                request.date_to.as_deref(),
            )
            .await?;

        Ok(AnalyticsPublisherOverviewResult::new(
            "appstore.analytics.publisher.overview.retrieve",
            overview,
        ))
    }

    async fn analytics_publisher_listings_list(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsPublisherListingsListRequest,
    ) -> AppstoreServiceResult<AnalyticsPublisherListingsListResult> {
        require_scope(context, "appstore.analytics.publisher")?;
        let publisher_id = resolve_publisher_id(&self.repository, context).await?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let listings = self
            .repository
            .list_publisher_listing_metrics(
                context,
                &publisher_id,
                request.date_from.as_deref(),
                request.date_to.as_deref(),
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = listings.len() > limit as usize;
        let listings: Vec<_> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|item| item.listing_id.clone())
        } else {
            None
        };

        Ok(AnalyticsPublisherListingsListResult::new(
            "appstore.analytics.publisher.listings.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn analytics_publisher_listings_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsPublisherListingRetrieveRequest,
    ) -> AppstoreServiceResult<AnalyticsPublisherListingRetrieveResult> {
        require_scope(context, "appstore.analytics.publisher")?;
        if request.listing_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Listing ID is required".to_string(),
            ));
        }

        let publisher_id = resolve_publisher_id(&self.repository, context).await?;
        let belongs = self
            .repository
            .listing_belongs_to_publisher(context, request.listing_id.trim(), &publisher_id)
            .await?;
        if !belongs {
            return Err(AppstoreServiceError::NotFound(format!(
                "Listing not found: {}",
                request.listing_id
            )));
        }

        let metrics = self
            .repository
            .find_metric_snapshots(
                context,
                request.listing_id.trim(),
                request.date_from.as_deref(),
                request.date_to.as_deref(),
            )
            .await?;

        Ok(AnalyticsPublisherListingRetrieveResult::new(
            "appstore.analytics.publisher.listings.retrieve",
            request.listing_id,
            metrics,
        ))
    }

    async fn analytics_operator_dashboard_retrieve(
        &self,
        context: &AppstoreRequestContext,
        _request: AnalyticsOperatorDashboardRequest,
    ) -> AppstoreServiceResult<AnalyticsOperatorDashboardResult> {
        require_scope(context, "appstore.analytics.operator")?;
        let dashboard = self
            .repository
            .count_operator_dashboard_stats(context)
            .await?;

        Ok(AnalyticsOperatorDashboardResult::new(
            "appstore.analytics.operator.dashboard.retrieve",
            dashboard,
        ))
    }

    async fn analytics_operator_search_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: AnalyticsOperatorSearchRequest,
    ) -> AppstoreServiceResult<AnalyticsOperatorSearchResult> {
        require_scope(context, "appstore.analytics.operator")?;
        let analytics = self
            .repository
            .find_operator_search_analytics(
                context,
                request.query.as_deref(),
                request.date_from.as_deref(),
                request.date_to.as_deref(),
                50,
            )
            .await?;

        Ok(AnalyticsOperatorSearchResult::new(
            "appstore.analytics.operator.search.retrieve",
            analytics,
        ))
    }

    async fn feedback_create(
        &self,
        context: &AppstoreRequestContext,
        request: FeedbackCreateRequest,
    ) -> AppstoreServiceResult<FeedbackCreateResult> {
        if request.content.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "Feedback content is required".to_string(),
            ));
        }

        let feedback = Feedback {
            id: Uuid::new_v4().to_string(),
            tenant_id: context.tenant_id.clone(),
            user_id: context.user_id.clone(),
            feedback_type: request.feedback_type.clone(),
            content: request.content.clone(),
            contact: request.contact.clone(),
            listing_id: request.listing_id.clone(),
            app_key: request.app_key.clone(),
            status: "submitted".to_string(),
            created_at: Utc::now(),
        };
        self.repository.insert_feedback(context, &feedback).await?;

        Ok(FeedbackCreateResult::new(
            "appstore.catalog.feedback.create",
            feedback,
        ))
    }

    async fn experts_list(
        &self,
        context: &AppstoreRequestContext,
        request: ExpertsListRequest,
    ) -> AppstoreServiceResult<ExpertsListResult> {
        let query = ExpertListQuery::from_request(&request)?;
        let rows = self
            .repository
            .find_expert_catalog_entries(context, query.as_repository_query())
            .await?;
        let (experts, next_cursor, has_more) = paginate_experts(rows, query.limit);

        Ok(ExpertsListResult::new(
            "appstore.catalog.experts.list",
            experts,
            next_cursor,
            has_more,
        ))
    }

    async fn expert_retrieve(
        &self,
        context: &AppstoreRequestContext,
        request: ExpertRetrieveRequest,
    ) -> AppstoreServiceResult<ExpertRetrieveResult> {
        let expert_ref = request.expert_ref.trim();
        if expert_ref.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "expertRef is required".to_string(),
            ));
        }

        match self
            .repository
            .find_expert_catalog_entry(context, expert_ref)
            .await?
        {
            Some(expert) => Ok(ExpertRetrieveResult::found(
                "appstore.catalog.experts.retrieve",
                expert,
            )),
            None => Ok(ExpertRetrieveResult::not_found(
                "appstore.catalog.experts.retrieve",
            )),
        }
    }
}

/// Listing ids referenced by a chart ranking JSON array
/// (`[{ "rank": 1, "listingId": "app-x", ... }]`).
fn chart_ranking_listing_ids(ranking: &serde_json::Value) -> impl Iterator<Item = String> + '_ {
    // The snapshot generator emits objects (`listingId`) while seeded/legacy
    // snapshots may store a plain id array; share one extractor so the
    // visibility gate sees the same ids in both shapes.
    listing_ids_from_chart_ranking(ranking).into_iter()
}

/// Drops ranking entries whose listing no longer passes the storefront
/// visibility gate; surviving entries keep their original order.
fn filter_chart_ranking(
    ranking: &serde_json::Value,
    visible: &std::collections::HashSet<String>,
) -> serde_json::Value {
    match ranking.as_array() {
        Some(entries) => serde_json::Value::Array(
            entries
                .iter()
                .filter(|entry| match entry {
                    serde_json::Value::String(id) => visible.contains(id),
                    serde_json::Value::Object(object) => object
                        .get("listingId")
                        .or_else(|| object.get("listing_id"))
                        .and_then(|value| value.as_str())
                        .is_some_and(|id| visible.contains(id)),
                    _ => false,
                })
                .cloned()
                .collect(),
        ),
        _ => ranking.clone(),
    }
}

/// Storefront visibility gate: public collections are published and in the
/// public audience scope.
fn collection_is_public(collection: &CatalogCollection) -> bool {
    collection.status == CollectionStatus::Published
        && collection.audience_scope == AudienceScope::Public
}

/// Featured slot visible on public surfaces: active, public audience, inside
/// its display window.
fn featured_slot_is_public(slot: &CatalogFeaturedSlot, now: DateTime<Utc>) -> bool {
    slot.status == FeaturedSlotStatus::Active
        && slot.audience_scope == AudienceScope::Public
        && slot.starts_at <= now
        && slot.ends_at >= now
}

impl<R> CatalogService<R>
where
    R: CatalogRepositoryPort,
{
    /// IDs of listings that pass the storefront visibility gate (active +
    /// visible, enforced by `find_listings_by_ids`).
    async fn visible_listing_ids(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: impl Iterator<Item = String>,
    ) -> std::collections::HashSet<String> {
        let unique: Vec<String> = {
            let mut seen = std::collections::HashSet::new();
            listing_ids
                .filter(|id| !id.trim().is_empty())
                .filter(|id| seen.insert(id.clone()))
                .collect()
        };
        if unique.is_empty() {
            return std::collections::HashSet::new();
        }
        let listings = self
            .repository
            .find_listings_by_ids(context, &unique, None)
            .await
            .unwrap_or_default();
        listings.into_iter().map(|summary| summary.id).collect()
    }

    /// Filters collection items to listings that pass the visibility gate.
    async fn filter_visible_collection_items(
        &self,
        context: &AppstoreRequestContext,
        items: Vec<CatalogCollectionItem>,
    ) -> AppstoreServiceResult<Vec<CatalogCollectionItem>> {
        let visible = self
            .visible_listing_ids(context, items.iter().map(|item| item.listing_id.clone()))
            .await;
        Ok(items
            .into_iter()
            .filter(|item| visible.contains(&item.listing_id))
            .collect())
    }
}
