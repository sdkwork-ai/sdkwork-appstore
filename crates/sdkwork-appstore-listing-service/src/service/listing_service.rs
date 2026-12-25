//! Listing service entrypoint.

use chrono::Utc;
use std::collections::HashMap;
use uuid::Uuid;

use crate::context::AppstoreRequestContext;
use crate::domain::commands::{
    AdminListListingsRequest, AdminRetrieveAppDownloadProfileRequest, AdminRetrieveListingRequest,
    AdminRetrieveListingsSummaryRequest, AdminUpdateAppDownloadProfileRequest,
    AdminUpdateListingStatusRequest, AdminUpdateListingVisibilityRequest,
    ApplyModerationDecisionRequest, AttachListingMediaRequest, BindListingCategoriesRequest,
    BootstrapPublisherAppRequest, CreateListingRequest, CreateListingSubmissionRequest,
    ListDeveloperOtherListingsRequest, ListListingMediaRequest, ListListingReleaseHistoryRequest,
    ListListingReleasesRequest, ListPublisherListingsRequest, ListSimilarListingsRequest,
    PublicRetrieveListingRequest, RatingUpdateRequest, RatingsListRequest,
    RemoveListingMediaRequest, RetrieveListingEditorialRequest, RetrieveListingRequest,
    UpdateListingRequest, UpdateListingRoleGrantsRequest, UpdateListingVisibilityPolicyRequest,
    UpdateRegionalAvailabilityRequest, UpsertListingLocalizationRequest,
};
use crate::domain::models::{
    AdminListingRecord, AppDownloadProfile, Listing, ListingCategoryBinding, ListingId,
    ListingLocalization, ListingMedia, ListingRating, ListingStatus, ListingSubmission,
    ListingType, MediaRole, PricingModel, RegionalAvailability, ReviewStatus, StoreApp,
    StorefrontVisibility, SubmissionStatus, SubmissionType,
};
use crate::domain::results::{
    AdminListListingsResult, AdminRetrieveAppDownloadProfileResult, AdminRetrieveListingResult,
    AdminRetrieveListingsSummaryResult, AdminUpdateAppDownloadProfileResult,
    AdminUpdateListingStatusResult, AdminUpdateListingVisibilityResult,
    ApplyModerationDecisionResult, AttachListingMediaResult, BindListingCategoriesResult,
    BootstrapPublisherAppResult, CreateListingResult, CreateListingSubmissionResult,
    ListDeveloperOtherListingsResult, ListListingMediaResult, ListListingReleaseHistoryResult,
    ListListingReleasesResult, ListPublisherListingsResult, ListSimilarListingsResult,
    ListingEditorialContent, ListingVisibilityPolicyResult, PublicRetrieveListingResult,
    RatingUpdateResult, RatingsListResult, RemoveListingMediaResult,
    RetrieveListingEditorialResult, RetrieveListingResult, UpdateListingResult,
    UpdateListingRoleGrantsResult, UpdateRegionalAvailabilityResult,
    UpsertListingLocalizationResult,
};
use crate::error::{AppstoreServiceError, AppstoreServiceResult};
use crate::ports::provider::AppReference;
use crate::ports::repository::ListingRepositoryPort;
use crate::visibility::normalize_listing_role_codes;
use sdkwork_appstore_authorization::operator_action::{
    action_code, target_type, OperatorActionDraft,
};

/// True when an operator-supplied text field carries no content.
fn blank(value: &Option<String>) -> bool {
    value
        .as_deref()
        .map(str::trim)
        .map(str::is_empty)
        .unwrap_or(true)
}

/// Mini-program platform tokens the storefront download panel can name.
const MINIPROGRAM_PLATFORM_CODES: &[&str] = &["wechat", "alipay", "douyin", "qq"];

/// Normalize one operator-supplied scan target.
///
/// Empty and whitespace-only input clears the target. Any other value must be an
/// absolute `http(s)` URL: the storefront renders it as a scannable code, so a
/// relative path or a non-HTTP scheme would produce an unscannable code.
fn normalize_download_target(
    field: &str,
    value: Option<&String>,
) -> AppstoreServiceResult<Option<String>> {
    let Some(trimmed) = value.map(|raw| raw.trim()).filter(|raw| !raw.is_empty()) else {
        return Ok(None);
    };
    if trimmed.chars().any(char::is_whitespace) {
        return Err(AppstoreServiceError::ValidationFailed(format!(
            "{field} must not contain whitespace"
        )));
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(AppstoreServiceError::ValidationFailed(format!(
            "{field} must be an absolute http(s) URL"
        )));
    }
    Ok(Some(trimmed.to_string()))
}

/// Normalize the optional mini-program platform token.
fn normalize_miniprogram_platform_code(
    value: Option<&String>,
) -> AppstoreServiceResult<Option<String>> {
    let Some(trimmed) = value.map(|raw| raw.trim()).filter(|raw| !raw.is_empty()) else {
        return Ok(None);
    };
    let normalized = trimmed.to_ascii_lowercase();
    if !MINIPROGRAM_PLATFORM_CODES.contains(&normalized.as_str()) {
        return Err(AppstoreServiceError::ValidationFailed(format!(
            "Unsupported mini-program platform code: {trimmed}"
        )));
    }
    Ok(Some(normalized))
}

fn validate_app_binding(
    reference: &AppReference,
    app_id: &str,
    app_key: &str,
) -> AppstoreServiceResult<()> {
    if reference.app_id != app_id {
        return Err(AppstoreServiceError::ValidationFailed(
            "app_id does not match platform record".to_string(),
        ));
    }
    if reference.app_key != app_key {
        return Err(AppstoreServiceError::ValidationFailed(
            "app_key does not match platform record".to_string(),
        ));
    }
    Ok(())
}
fn is_valid_app_key(app_key: &str) -> bool {
    let trimmed = app_key.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return false;
    }
    let mut previous_hyphen = false;
    for ch in trimmed.chars() {
        if ch == '-' {
            if previous_hyphen {
                return false;
            }
            previous_hyphen = true;
            continue;
        }
        previous_hyphen = false;
        if !ch.is_ascii_lowercase() && !ch.is_ascii_digit() {
            return false;
        }
    }
    !trimmed.starts_with('-') && !trimmed.ends_with('-')
}

#[async_trait::async_trait]
pub trait ListingOperations {
    async fn retrieve_listing(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveListingRequest,
    ) -> AppstoreServiceResult<RetrieveListingResult>;

    async fn create_listing(
        &self,
        context: &AppstoreRequestContext,
        request: CreateListingRequest,
    ) -> AppstoreServiceResult<CreateListingResult>;

    async fn bootstrap_publisher_app(
        &self,
        context: &AppstoreRequestContext,
        request: BootstrapPublisherAppRequest,
    ) -> AppstoreServiceResult<BootstrapPublisherAppResult>;

    async fn update_listing(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateListingRequest,
    ) -> AppstoreServiceResult<UpdateListingResult>;

    async fn upsert_localization(
        &self,
        context: &AppstoreRequestContext,
        request: UpsertListingLocalizationRequest,
    ) -> AppstoreServiceResult<UpsertListingLocalizationResult>;

    async fn list_media(
        &self,
        context: &AppstoreRequestContext,
        request: ListListingMediaRequest,
    ) -> AppstoreServiceResult<ListListingMediaResult>;

    async fn attach_media(
        &self,
        context: &AppstoreRequestContext,
        request: AttachListingMediaRequest,
    ) -> AppstoreServiceResult<AttachListingMediaResult>;

    async fn remove_media(
        &self,
        context: &AppstoreRequestContext,
        request: RemoveListingMediaRequest,
    ) -> AppstoreServiceResult<RemoveListingMediaResult>;

    async fn bind_categories(
        &self,
        context: &AppstoreRequestContext,
        request: BindListingCategoriesRequest,
    ) -> AppstoreServiceResult<BindListingCategoriesResult>;

    async fn update_regional_availability(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateRegionalAvailabilityRequest,
    ) -> AppstoreServiceResult<UpdateRegionalAvailabilityResult>;

    async fn list_releases(
        &self,
        context: &AppstoreRequestContext,
        request: ListListingReleasesRequest,
    ) -> AppstoreServiceResult<ListListingReleasesResult>;

    async fn list_publisher_listings(
        &self,
        context: &AppstoreRequestContext,
        request: ListPublisherListingsRequest,
    ) -> AppstoreServiceResult<ListPublisherListingsResult>;

    async fn create_submission(
        &self,
        context: &AppstoreRequestContext,
        request: CreateListingSubmissionRequest,
    ) -> AppstoreServiceResult<CreateListingSubmissionResult>;

    async fn apply_moderation_decision(
        &self,
        context: &AppstoreRequestContext,
        request: ApplyModerationDecisionRequest,
    ) -> AppstoreServiceResult<ApplyModerationDecisionResult>;

    async fn admin_list_listings(
        &self,
        context: &AppstoreRequestContext,
        request: AdminListListingsRequest,
    ) -> AppstoreServiceResult<AdminListListingsResult>;

    /// Aggregate the operator inventory counters over every matching listing.
    async fn admin_retrieve_listings_summary(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveListingsSummaryRequest,
    ) -> AppstoreServiceResult<AdminRetrieveListingsSummaryResult>;

    async fn admin_retrieve_listing(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveListingRequest,
    ) -> AppstoreServiceResult<AdminRetrieveListingResult>;

    /// Public-market listing page (tenant-global tier, active listings).
    async fn admin_public_list_listings(
        &self,
        context: &AppstoreRequestContext,
        request: AdminListListingsRequest,
    ) -> AppstoreServiceResult<AdminListListingsResult>;

    /// Clone one public-market listing into the caller's organization.
    async fn admin_import_public_listing(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveListingRequest,
    ) -> AppstoreServiceResult<AdminRetrieveListingResult>;

    async fn admin_update_visibility(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateListingVisibilityRequest,
    ) -> AppstoreServiceResult<AdminUpdateListingVisibilityResult>;

    /// Read the tenant's listing role-visibility switch.
    async fn retrieve_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<ListingVisibilityPolicyResult>;

    /// Compare-and-set the tenant's listing role-visibility switch.
    async fn update_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateListingVisibilityPolicyRequest,
    ) -> AppstoreServiceResult<ListingVisibilityPolicyResult>;

    /// Replace one listing's complete role grant set.
    async fn update_listing_role_grants(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateListingRoleGrantsRequest,
    ) -> AppstoreServiceResult<UpdateListingRoleGrantsResult>;

    /// Operator lifecycle transition: reinstate, suspend, or delist a listing.
    ///
    /// This is the operator-side counterpart of moderation approval: approval
    /// publishes, this operation removes an application from sale or restores it,
    /// and every transition is appended to the operator action ledger.
    async fn admin_update_status(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateListingStatusRequest,
    ) -> AppstoreServiceResult<AdminUpdateListingStatusResult>;

    /// Read the operator-owned scan targets of one application.
    async fn admin_retrieve_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveAppDownloadProfileRequest,
    ) -> AppstoreServiceResult<AdminRetrieveAppDownloadProfileResult>;

    /// Replace the operator-owned scan targets of one application.
    async fn admin_update_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateAppDownloadProfileRequest,
    ) -> AppstoreServiceResult<AdminUpdateAppDownloadProfileResult>;

    async fn public_retrieve_listing(
        &self,
        context: &AppstoreRequestContext,
        request: PublicRetrieveListingRequest,
    ) -> AppstoreServiceResult<PublicRetrieveListingResult>;

    async fn list_release_history(
        &self,
        context: &AppstoreRequestContext,
        request: ListListingReleaseHistoryRequest,
    ) -> AppstoreServiceResult<ListListingReleaseHistoryResult>;

    async fn list_similar_listings(
        &self,
        context: &AppstoreRequestContext,
        request: ListSimilarListingsRequest,
    ) -> AppstoreServiceResult<ListSimilarListingsResult>;

    async fn list_developer_other_listings(
        &self,
        context: &AppstoreRequestContext,
        request: ListDeveloperOtherListingsRequest,
    ) -> AppstoreServiceResult<ListDeveloperOtherListingsResult>;

    async fn retrieve_listing_editorial(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveListingEditorialRequest,
    ) -> AppstoreServiceResult<RetrieveListingEditorialResult>;

    async fn ratings_list(
        &self,
        context: &AppstoreRequestContext,
        request: RatingsListRequest,
    ) -> AppstoreServiceResult<RatingsListResult>;

    async fn rating_update(
        &self,
        context: &AppstoreRequestContext,
        request: RatingUpdateRequest,
    ) -> AppstoreServiceResult<RatingUpdateResult>;
}

#[derive(Clone)]
pub struct ListingService<R> {
    repository: R,
    platform_provider: Option<std::sync::Arc<dyn crate::ports::provider::ListingProviderPort>>,
    media_provider: Option<std::sync::Arc<dyn crate::ports::provider::ListingProviderPort>>,
    moderation_port: Option<std::sync::Arc<dyn crate::ports::moderation::SubmissionModerationPort>>,
    search_projection:
        Option<std::sync::Arc<dyn crate::ports::search_projection::ListingSearchProjectionPort>>,
}

impl<R: std::fmt::Debug> std::fmt::Debug for ListingService<R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListingService")
            .field("repository", &self.repository)
            .field("platform_provider", &self.platform_provider.is_some())
            .field("media_provider", &self.media_provider.is_some())
            .field("moderation_port", &self.moderation_port.is_some())
            .field("search_projection", &self.search_projection.is_some())
            .finish()
    }
}

impl<R> ListingService<R> {
    pub fn new(repository: R) -> Self {
        Self {
            repository,
            platform_provider: None,
            media_provider: None,
            moderation_port: None,
            search_projection: None,
        }
    }

    pub fn with_platform_provider(
        mut self,
        provider: std::sync::Arc<dyn crate::ports::provider::ListingProviderPort>,
    ) -> Self {
        self.platform_provider = Some(provider);
        self
    }

    pub fn with_media_provider(
        mut self,
        provider: std::sync::Arc<dyn crate::ports::provider::ListingProviderPort>,
    ) -> Self {
        self.media_provider = Some(provider);
        self
    }

    pub fn with_moderation_port(
        mut self,
        port: std::sync::Arc<dyn crate::ports::moderation::SubmissionModerationPort>,
    ) -> Self {
        self.moderation_port = Some(port);
        self
    }

    pub fn with_search_projection(
        mut self,
        port: std::sync::Arc<dyn crate::ports::search_projection::ListingSearchProjectionPort>,
    ) -> Self {
        self.search_projection = Some(port);
        self
    }
}

impl<R> ListingService<R>
where
    R: ListingRepositoryPort,
{
    async fn project_search_upsert(&self, context: &AppstoreRequestContext, listing: &Listing) {
        let Some(projection) = &self.search_projection else {
            return;
        };
        let localization = match self
            .repository
            .find_localization(context, &listing.id, &listing.default_locale)
            .await
        {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(
                    listing_id = %listing.id.as_str(),
                    "search index projection localization lookup failed: {error}"
                );
                return;
            }
        };
        let title = localization
            .as_ref()
            .map(|value| value.display_name.clone())
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| listing.listing_slug.clone());
        let description = localization
            .as_ref()
            .map(|value| value.short_description.clone())
            .unwrap_or_default();
        let document =
            crate::ports::search_projection::PublishedListingSearchDocument::from_listing(
                listing,
                title,
                description,
            );
        if let Err(error) = projection.upsert_published_listing(&document).await {
            tracing::warn!(
                listing_id = %listing.id.as_str(),
                "search index projection failed: {error}"
            );
        }
    }

    async fn project_search_remove(&self, listing: &Listing) {
        let Some(projection) = &self.search_projection else {
            return;
        };
        if let Err(error) = projection
            .remove_listing(&listing.tenant_id, listing.id.as_str())
            .await
        {
            tracing::warn!(
                listing_id = %listing.id.as_str(),
                "search index removal failed: {error}"
            );
        }
    }

    fn listing_is_search_indexed(listing: &Listing) -> bool {
        listing.listing_status == ListingStatus::Active
            && listing.published_at.is_some()
            && listing.storefront_visibility != StorefrontVisibility::Hidden
    }

    fn require_scope(
        context: &AppstoreRequestContext,
        required: &str,
    ) -> AppstoreServiceResult<()> {
        if sdkwork_appstore_authorization::scope_granted(&context.permission_scopes, required) {
            Ok(())
        } else {
            Err(AppstoreServiceError::PermissionDenied(
                sdkwork_appstore_authorization::missing_scope_message(required),
            ))
        }
    }

    fn require_user_id(context: &AppstoreRequestContext) -> AppstoreServiceResult<String> {
        let user_id = context.user_id.trim();
        if user_id.is_empty() || user_id == "system" {
            return Err(AppstoreServiceError::PermissionDenied(
                "Authenticated user is required".to_string(),
            ));
        }
        Ok(user_id.to_string())
    }

    fn listing_is_visible_to_public(listing: &Listing) -> bool {
        listing.is_visible()
    }

    /// Requires the caller to be the publisher owner or an accepted member.
    async fn ensure_publisher_access(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
    ) -> AppstoreServiceResult<()> {
        let user_id = Self::require_user_id(context)?;
        let role = self
            .repository
            .find_publisher_member_role(context, publisher_id, &user_id)
            .await?;
        if role.is_none() {
            return Err(AppstoreServiceError::PermissionDenied(
                "Publisher membership is required".to_string(),
            ));
        }
        Ok(())
    }

    /// Requires the caller to own the listing's publisher or hold an admin scope.
    async fn ensure_listing_publisher_access(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> AppstoreServiceResult<()> {
        if Self::require_scope(context, "appstore.listings.admin").is_ok() {
            if context.organization_id != listing.organization_id {
                return Err(AppstoreServiceError::NotFound(format!(
                    "Listing not found: {}",
                    listing.id.as_str()
                )));
            }
            return Ok(());
        }
        self.ensure_publisher_access(context, &listing.publisher_id)
            .await
    }

    /// The visibility switch is a tenant-wide row (`appstore_listing_visibility_policy`
    /// has no organization column). A positive organization admin must not mutate or
    /// interpret it as its own resource policy.
    fn require_tenant_visibility_policy_scope(
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<()> {
        if context.organization_id == "0" {
            Ok(())
        } else {
            Err(AppstoreServiceError::PermissionDenied(
                "Listing visibility policy requires the tenant-global scope".to_string(),
            ))
        }
    }

    /// Listing detail read gate: public listings are readable by everyone;
    /// non-public listings only by the owning publisher or admins.
    async fn ensure_listing_read_access(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> AppstoreServiceResult<()> {
        if Self::listing_is_visible_to_public(listing) {
            if self
                .repository
                .listing_role_visibility_allows(context, listing)
                .await?
            {
                return Ok(());
            }
            // A role-hidden public listing is indistinguishable from a missing
            // one for an ordinary consumer; its owner/operator keeps access.
            return match self.ensure_listing_publisher_access(context, listing).await {
                Ok(()) => Ok(()),
                Err(AppstoreServiceError::PermissionDenied(_)) => {
                    Err(AppstoreServiceError::NotFound(format!(
                        "Listing not found: {}",
                        listing.id.as_str()
                    )))
                }
                Err(error) => Err(error),
            };
        }
        self.ensure_listing_publisher_access(context, listing).await
    }
}

#[async_trait::async_trait]
impl<R> ListingOperations for ListingService<R>
where
    R: ListingRepositoryPort,
{
    async fn retrieve_listing(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveListingRequest,
    ) -> AppstoreServiceResult<RetrieveListingResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?;

        match listing {
            Some(mut listing) => {
                self.ensure_listing_read_access(context, &listing).await?;
                // Contract (openapi ListingDetail allOf ListingSummary): the
                // detail response carries the app distribution projection so
                // clients can resolve the acquisition mode (web open /
                // installer download / QR). Best effort — a missing app row
                // degrades to fields absent, not a failed read.
                if let Ok(Some(distribution)) = self
                    .repository
                    .find_app_distribution(context, &listing.app_id)
                    .await
                {
                    listing.platforms = Some(distribution.platforms);
                    listing.access_url = distribution.access_url;
                }
                Ok(RetrieveListingResult::found(
                    "appstore.listings.retrieve",
                    listing,
                ))
            }
            None => Ok(RetrieveListingResult::not_found(
                "appstore.listings.retrieve",
            )),
        }
    }

    async fn create_listing(
        &self,
        context: &AppstoreRequestContext,
        request: CreateListingRequest,
    ) -> AppstoreServiceResult<CreateListingResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        if request.publisher_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "publisher_id is required".to_string(),
            ));
        }
        self.ensure_publisher_access(context, &request.publisher_id)
            .await?;
        if request.app_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "app_id is required".to_string(),
            ));
        }
        if request.app_key.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "app_key is required".to_string(),
            ));
        }
        if request.default_locale.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "default_locale is required".to_string(),
            ));
        }

        let app_id = request.app_id.trim();
        let app_key = request.app_key.trim();

        if let Some(provider) = &self.platform_provider {
            let reference = provider
                .resolve_app(&context.tenant_id, app_id)
                .await
                .map_err(AppstoreServiceError::ValidationFailed)?;
            validate_app_binding(&reference, app_id, app_key)?;
        }

        let existing = self
            .repository
            .find_listing_by_app_id(context, &request.app_id)
            .await?;
        if existing.is_some() {
            return Err(AppstoreServiceError::AlreadyExists(
                "Listing already exists for this app_id".to_string(),
            ));
        }

        let now = Utc::now();
        let listing_id = ListingId::new(Uuid::new_v4().to_string());
        let listing_no = format!(
            "LST-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        );

        let listing_slug = request
            .listing_slug
            .unwrap_or_else(|| format!("listing-{}", &listing_id.as_str()[..8]));

        let pricing_model = request
            .pricing_model
            .and_then(|p| PricingModel::from_str(&p))
            .unwrap_or(PricingModel::Free);

        let listing = Listing {
            id: listing_id,
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            publisher_id: request.publisher_id,
            listing_no,
            app_id: request.app_id,
            app_key: request.app_key,
            listing_slug,
            listing_type: ListingType::App,
            pricing_model,
            listing_status: ListingStatus::Draft,
            storefront_visibility: StorefrontVisibility::Hidden,
            review_status: ReviewStatus::NotSubmitted,
            platforms: None,
            access_url: None,
            remixable: false,
            primary_category_id: None,
            default_locale: request.default_locale,
            age_rating_code: None,
            content_rating_json: serde_json::Value::Object(serde_json::Map::new()),
            official_website_url: None,
            support_url: None,
            privacy_policy_url: None,
            comments_thread_id: None,
            commerce_product_id: None,
            current_release_id: None,
            featured_score: 0,
            download_count: 0,
            average_rating: None,
            rating_count: 0,
            version: 1,
            submitted_at: None,
            published_at: None,
            delisted_at: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_listing(context, &listing).await?;

        Ok(CreateListingResult::created(
            "appstore.listings.create",
            listing,
        ))
    }

    async fn bootstrap_publisher_app(
        &self,
        context: &AppstoreRequestContext,
        request: BootstrapPublisherAppRequest,
    ) -> AppstoreServiceResult<BootstrapPublisherAppResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let app_key = request.app_key.trim();
        let display_name = request.display_name.trim();
        let default_locale = request.default_locale.trim();
        let publisher_id = request.publisher_id.trim();

        if publisher_id.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "publisher_id is required".to_string(),
            ));
        }
        self.ensure_publisher_access(context, publisher_id).await?;
        if !is_valid_app_key(app_key) {
            return Err(AppstoreServiceError::ValidationFailed(
                "app_key must be lower-kebab-case".to_string(),
            ));
        }
        if display_name.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "display_name is required".to_string(),
            ));
        }
        if default_locale.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "default_locale is required".to_string(),
            ));
        }

        if self
            .repository
            .find_app_by_key(context, app_key)
            .await?
            .is_some()
        {
            return Err(AppstoreServiceError::AlreadyExists(
                "app_key already exists".to_string(),
            ));
        }

        let now = Utc::now();
        let app_id = Uuid::new_v4().to_string();
        let listing_id = ListingId::new(Uuid::new_v4().to_string());
        let app_no = format!(
            "APP-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        );
        let listing_no = format!(
            "LST-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        );
        let listing_slug = request.listing_slug.unwrap_or_else(|| app_key.to_string());
        let app_type = request.app_type.unwrap_or_else(|| "APP_REACT".to_string());
        let pricing_model = request
            .pricing_model
            .and_then(|p| PricingModel::from_str(&p))
            .unwrap_or(PricingModel::Free);

        let app = StoreApp {
            id: app_id.clone(),
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            publisher_id: publisher_id.to_string(),
            app_no,
            app_key: app_key.to_string(),
            app_slug: app_key.to_string(),
            display_name: display_name.to_string(),
            default_locale: default_locale.to_string(),
            app_type,
            app_status: "draft".to_string(),
            distribution_status: "internal".to_string(),
            review_status: "not_submitted".to_string(),
            current_listing_id: Some(listing_id.as_str().to_string()),
            created_at: now,
            updated_at: now,
        };

        let listing = Listing {
            id: listing_id,
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            publisher_id: publisher_id.to_string(),
            listing_no,
            app_id,
            app_key: app_key.to_string(),
            listing_slug,
            listing_type: ListingType::App,
            pricing_model,
            listing_status: ListingStatus::Draft,
            storefront_visibility: StorefrontVisibility::Hidden,
            review_status: ReviewStatus::NotSubmitted,
            platforms: None,
            access_url: None,
            remixable: false,
            primary_category_id: None,
            default_locale: default_locale.to_string(),
            age_rating_code: None,
            content_rating_json: serde_json::Value::Object(serde_json::Map::new()),
            official_website_url: None,
            support_url: None,
            privacy_policy_url: None,
            comments_thread_id: None,
            commerce_product_id: None,
            current_release_id: None,
            featured_score: 0,
            download_count: 0,
            average_rating: None,
            rating_count: 0,
            version: 1,
            submitted_at: None,
            published_at: None,
            delisted_at: None,
            deleted_at: None,
            created_at: now,
            updated_at: now,
        };

        self.repository
            .bootstrap_app_and_listing(context, &app, &listing)
            .await?;

        Ok(BootstrapPublisherAppResult::created(
            "appstore.publishers.me.apps.create",
            app,
            listing,
        ))
    }

    async fn update_listing(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateListingRequest,
    ) -> AppstoreServiceResult<UpdateListingResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let mut listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if !listing.can_update() {
            return Err(AppstoreServiceError::InvalidState(
                "Listing cannot be updated in current state".to_string(),
            ));
        }

        let mut updated_fields = Vec::new();

        if let Some(pricing_model) = request.pricing_model {
            let model = PricingModel::from_str(&pricing_model).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid pricing model: {}",
                    pricing_model
                ))
            })?;
            listing.pricing_model = model;
            updated_fields.push("pricing_model".to_string());
        }

        if let Some(url) = request.official_website_url {
            listing.official_website_url = Some(url);
            updated_fields.push("official_website_url".to_string());
        }

        if let Some(url) = request.support_url {
            listing.support_url = Some(url);
            updated_fields.push("support_url".to_string());
        }

        if let Some(url) = request.privacy_policy_url {
            listing.privacy_policy_url = Some(url);
            updated_fields.push("privacy_policy_url".to_string());
        }

        if updated_fields.is_empty() {
            return Ok(UpdateListingResult::updated(
                "appstore.listings.update",
                listing,
            ));
        }

        listing.version += 1;
        listing.updated_at = Utc::now();

        self.repository.update_listing(context, &listing).await?;

        Ok(UpdateListingResult::updated(
            "appstore.listings.update",
            listing,
        ))
    }

    async fn upsert_localization(
        &self,
        context: &AppstoreRequestContext,
        request: UpsertListingLocalizationRequest,
    ) -> AppstoreServiceResult<UpsertListingLocalizationResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if !listing.can_update() {
            return Err(AppstoreServiceError::InvalidState(
                "Listing cannot be updated in current state".to_string(),
            ));
        }

        if request.display_name.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "display_name is required".to_string(),
            ));
        }
        if request.short_description.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "short_description is required".to_string(),
            ));
        }
        if request.full_description.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "full_description is required".to_string(),
            ));
        }

        let now = Utc::now();
        let existing = self
            .repository
            .find_localization(context, &listing_id, &request.locale)
            .await?;

        let keywords_json = match request.keywords {
            Some(keywords) => serde_json::to_value(keywords).unwrap_or_default(),
            None => serde_json::Value::Array(vec![]),
        };

        let localization = ListingLocalization {
            id: existing
                .as_ref()
                .map(|l| l.id.clone())
                .unwrap_or_else(|| Uuid::new_v4().to_string()),
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            listing_id: listing_id.clone(),
            locale: request.locale,
            display_name: request.display_name,
            subtitle: request.subtitle,
            short_description: request.short_description,
            full_description: request.full_description,
            whats_new_summary: request.whats_new_summary,
            keywords_json,
            created_at: existing.as_ref().map(|l| l.created_at).unwrap_or(now),
            updated_at: now,
        };

        self.repository
            .upsert_localization(context, &localization)
            .await?;

        Ok(UpsertListingLocalizationResult::upserted(
            "appstore.listings.localization.update",
            localization,
        ))
    }

    async fn list_media(
        &self,
        context: &AppstoreRequestContext,
        request: ListListingMediaRequest,
    ) -> AppstoreServiceResult<ListListingMediaResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_read_access(context, &listing).await?;

        let media = self
            .repository
            .find_media_by_listing(context, &listing_id)
            .await?;

        Ok(ListListingMediaResult::new(
            "appstore.listings.media.list",
            media,
        ))
    }

    async fn attach_media(
        &self,
        context: &AppstoreRequestContext,
        request: AttachListingMediaRequest,
    ) -> AppstoreServiceResult<AttachListingMediaResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if !listing.can_update() {
            return Err(AppstoreServiceError::InvalidState(
                "Listing cannot be updated in current state".to_string(),
            ));
        }

        let media_role = MediaRole::from_str(&request.media_role).ok_or_else(|| {
            AppstoreServiceError::ValidationFailed(format!(
                "Invalid media role: {}",
                request.media_role
            ))
        })?;

        if request.media_resource_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "media_resource_id is required".to_string(),
            ));
        }

        let media_resource_id = request.media_resource_id.trim().to_string();
        let drive_node_id = if let Some(provider) = &self.media_provider {
            Some(
                provider
                    .resolve_media_resource(&context.tenant_id, &media_resource_id)
                    .await
                    .map_err(AppstoreServiceError::ValidationFailed)?
                    .drive_node_id,
            )
        } else {
            None
        };

        let now = Utc::now();
        let media = ListingMedia {
            id: Uuid::new_v4().to_string(),
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            listing_id,
            media_role,
            media_resource_id,
            drive_node_id,
            platform_scope: request.platform_scope.unwrap_or_else(|| "ALL".to_string()),
            sort_order: 0,
            locale: request.locale,
            created_at: now,
            updated_at: now,
        };

        self.repository.insert_media(context, &media).await?;

        Ok(AttachListingMediaResult::attached(
            "appstore.listings.media.create",
            media,
        ))
    }

    async fn remove_media(
        &self,
        context: &AppstoreRequestContext,
        request: RemoveListingMediaRequest,
    ) -> AppstoreServiceResult<RemoveListingMediaResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if !listing.can_update() {
            return Err(AppstoreServiceError::InvalidState(
                "Listing cannot be updated in current state".to_string(),
            ));
        }

        let media = self
            .repository
            .find_media_by_id(context, &request.media_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Media not found: {}", request.media_id))
            })?;

        if media.listing_id != listing_id {
            return Err(AppstoreServiceError::PermissionDenied(
                "Media does not belong to this listing".to_string(),
            ));
        }

        self.repository
            .delete_media(context, &request.media_id)
            .await?;

        Ok(RemoveListingMediaResult::removed(
            "appstore.listings.media.delete",
        ))
    }

    async fn bind_categories(
        &self,
        context: &AppstoreRequestContext,
        request: BindListingCategoriesRequest,
    ) -> AppstoreServiceResult<BindListingCategoriesResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let mut listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if !listing.can_update() {
            return Err(AppstoreServiceError::InvalidState(
                "Listing cannot be updated in current state".to_string(),
            ));
        }

        if request.category_ids.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "At least one category is required".to_string(),
            ));
        }

        let primary_id = request
            .primary_category_id
            .or_else(|| request.category_ids.first().cloned());

        let bindings: Vec<ListingCategoryBinding> = request
            .category_ids
            .iter()
            .map(|cat_id| ListingCategoryBinding {
                id: Uuid::new_v4().to_string(),
                tenant_id: context.tenant_id.clone(),
                listing_id: listing_id.clone(),
                category_id: cat_id.clone(),
                is_primary: Some(cat_id.as_str()) == primary_id.as_deref(),
                created_at: Utc::now(),
            })
            .collect();

        self.repository
            .replace_category_bindings(context, &listing_id, &bindings)
            .await?;

        listing.primary_category_id = primary_id;
        listing.version += 1;
        listing.updated_at = Utc::now();
        self.repository.update_listing(context, &listing).await?;

        Ok(BindListingCategoriesResult::bound(
            "appstore.listings.categories.update",
            listing,
            bindings,
        ))
    }

    async fn update_regional_availability(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateRegionalAvailabilityRequest,
    ) -> AppstoreServiceResult<UpdateRegionalAvailabilityResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if request.regions.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "At least one region is required".to_string(),
            ));
        }

        let now = Utc::now();
        let availabilities: Vec<RegionalAvailability> = request
            .regions
            .iter()
            .map(|region| RegionalAvailability {
                id: Uuid::new_v4().to_string(),
                tenant_id: context.tenant_id.clone(),
                organization_id: context.organization_id.clone(),
                listing_id: listing_id.clone(),
                region_code: region.region_code.clone(),
                availability_status: region.availability_status.clone(),
                effective_at: now,
                expires_at: None,
                created_at: now,
                updated_at: now,
            })
            .collect();

        self.repository
            .replace_regional_availability(context, &listing_id, &availabilities)
            .await?;

        Ok(UpdateRegionalAvailabilityResult::updated(
            "appstore.listings.regions.update",
            availabilities,
        ))
    }

    async fn list_releases(
        &self,
        context: &AppstoreRequestContext,
        request: ListListingReleasesRequest,
    ) -> AppstoreServiceResult<ListListingReleasesResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_read_access(context, &listing).await?;

        // Publisher callers manage all release states; every other reader of a
        // public listing sees published releases only.
        let publisher_view = !Self::listing_is_visible_to_public(&listing)
            || self
                .ensure_listing_publisher_access(context, &listing)
                .await
                .is_ok();

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let releases = self
            .repository
            .find_releases_by_listing(
                context,
                &listing_id,
                request.cursor.as_deref(),
                limit + 1,
                !publisher_view,
            )
            .await?;

        let has_more = releases.len() > limit as usize;
        let releases: Vec<serde_json::Value> = releases.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            releases
                .last()
                .and_then(|r| r.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
        } else {
            None
        };

        Ok(ListListingReleasesResult::new(
            "appstore.listings.releases.list",
            releases,
            next_cursor,
            has_more,
        ))
    }

    async fn list_publisher_listings(
        &self,
        context: &AppstoreRequestContext,
        request: ListPublisherListingsRequest,
    ) -> AppstoreServiceResult<ListPublisherListingsResult> {
        if request.publisher_id.trim().is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "publisher_id is required".to_string(),
            ));
        }
        if Self::require_scope(context, "appstore.listings.admin").is_err() {
            self.ensure_publisher_access(context, request.publisher_id.trim())
                .await?;
        }

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let listings = self
            .repository
            .find_listings_by_publisher(
                context,
                request.publisher_id.trim(),
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = listings.len() > limit as usize;
        let listings: Vec<Listing> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings
                .last()
                .map(|listing| listing.id.as_str().to_string())
        } else {
            None
        };

        Ok(ListPublisherListingsResult::new(
            "appstore.publishers.me.listings.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn create_submission(
        &self,
        context: &AppstoreRequestContext,
        request: CreateListingSubmissionRequest,
    ) -> AppstoreServiceResult<CreateListingSubmissionResult> {
        Self::require_scope(context, "appstore.listings.write")?;
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_publisher_access(context, &listing)
            .await?;

        if !listing.can_submit() {
            return Err(AppstoreServiceError::InvalidState(
                "Listing cannot be submitted in current state".to_string(),
            ));
        }

        let submission_type =
            SubmissionType::from_str(&request.submission_type).ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid submission type: {}",
                    request.submission_type
                ))
            })?;

        let existing_submissions = self
            .repository
            .find_submissions_by_listing(context, &listing_id)
            .await?;

        let has_pending = existing_submissions.iter().any(|s| {
            matches!(
                s.submission_status,
                SubmissionStatus::Submitted | SubmissionStatus::UnderReview
            )
        });
        if has_pending {
            return Err(AppstoreServiceError::Conflict(
                "A submission is already pending for this listing".to_string(),
            ));
        }

        let now = Utc::now();
        let submission_id = Uuid::new_v4().to_string();
        let submission_no = format!(
            "SUB-{}",
            Uuid::new_v4()
                .to_string()
                .split('-')
                .next()
                .unwrap_or_default()
        );

        let idempotency_key = request
            .idempotency_key
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        let submission = ListingSubmission {
            id: submission_id,
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            listing_id: listing_id.clone(),
            release_id: request.release_id,
            submission_no,
            submission_type,
            submission_status: SubmissionStatus::Submitted,
            submitted_by: context.user_id.clone(),
            submitted_at: now,
            payload_snapshot_json: serde_json::Value::Object(serde_json::Map::new()),
            idempotency_key,
            created_at: now,
            updated_at: now,
        };

        self.repository
            .insert_submission(context, &submission)
            .await?;

        let mut updated_listing = listing;
        updated_listing.review_status = ReviewStatus::Pending;
        updated_listing.submitted_at = Some(now);
        updated_listing.version += 1;
        updated_listing.updated_at = now;
        self.repository
            .update_listing(context, &updated_listing)
            .await?;

        if let Some(port) = &self.moderation_port {
            port.enqueue_submission_review(context, &submission).await?;
        }

        Ok(CreateListingSubmissionResult::created(
            "appstore.listings.submissions.create",
            submission,
        ))
    }

    async fn apply_moderation_decision(
        &self,
        context: &AppstoreRequestContext,
        request: ApplyModerationDecisionRequest,
    ) -> AppstoreServiceResult<ApplyModerationDecisionResult> {
        // Internal decision projection: only moderation-decide scopes or the
        // trusted system caller may apply a decision onto the listing aggregate.
        if context.user_id != "system"
            && Self::require_scope(context, "appstore.moderation.decide").is_err()
            && Self::require_scope(context, "appstore.listings.admin").is_err()
        {
            return Err(AppstoreServiceError::PermissionDenied(
                "Moderation decision scope is required".to_string(),
            ));
        }
        let mut submission = self
            .repository
            .find_submission_by_id(context, &request.submission_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Submission not found: {}",
                    request.submission_id
                ))
            })?;

        let listing_id = submission.listing_id.clone();
        let mut listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!(
                    "Listing not found: {}",
                    listing_id.as_str()
                ))
            })?;

        let now = Utc::now();
        // Crash consistency: the decision commits before the listing
        // projection runs, and `can_decide` is terminal — a retry after a
        // projection crash must be an idempotent success, not a conflict.
        if request.decision_type.eq_ignore_ascii_case("APPROVE")
            && submission.submission_status == SubmissionStatus::Approved
            && listing.review_status == ReviewStatus::Approved
            && listing.listing_status == ListingStatus::Active
        {
            return Ok(ApplyModerationDecisionResult::applied(
                "appstore.listings.moderation.apply",
                listing,
                submission,
            ));
        }
        match request.decision_type.to_ascii_uppercase().as_str() {
            "APPROVE" => {
                // A suspended/delisted listing must not be resurrected by a
                // late decision projection; admins delist deliberately.
                if matches!(
                    listing.listing_status,
                    ListingStatus::Suspended | ListingStatus::Delisted
                ) {
                    return Err(AppstoreServiceError::Conflict(
                        "Listing is suspended or delisted; approval cannot reactivate it"
                            .to_string(),
                    ));
                }
                submission.submission_status = SubmissionStatus::Approved;
                listing.review_status = ReviewStatus::Approved;
                listing.listing_status = ListingStatus::Active;
                if listing.storefront_visibility == StorefrontVisibility::Hidden {
                    listing.storefront_visibility = StorefrontVisibility::Visible;
                }
                listing.published_at = Some(now);
                if let Some(release_id) = submission.release_id.clone() {
                    listing.current_release_id = Some(release_id.clone());
                    // Moderation approval is the act of publishing: transition
                    // the release so check_update (which skips non-published
                    // releases) can actually serve it.
                    self.repository
                        .publish_release(context, &release_id)
                        .await?;
                }
            }
            "REJECT" => {
                submission.submission_status = SubmissionStatus::Rejected;
                listing.review_status = ReviewStatus::Rejected;
            }
            "REQUEST_CHANGES" => {
                submission.submission_status = SubmissionStatus::Rejected;
                listing.review_status = ReviewStatus::NotSubmitted;
            }
            other => {
                return Err(AppstoreServiceError::ValidationFailed(format!(
                    "Invalid moderation decision type: {other}"
                )));
            }
        }

        submission.updated_at = now;
        listing.version += 1;
        listing.updated_at = now;

        self.repository
            .update_submission(context, &submission)
            .await?;
        self.repository.update_listing(context, &listing).await?;

        if request.decision_type.eq_ignore_ascii_case("APPROVE") {
            self.project_search_upsert(context, &listing).await;
        }

        Ok(ApplyModerationDecisionResult::applied(
            "appstore.listings.moderation.apply",
            listing,
            submission,
        ))
    }

    async fn admin_list_listings(
        &self,
        context: &AppstoreRequestContext,
        request: AdminListListingsRequest,
    ) -> AppstoreServiceResult<AdminListListingsResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        // A blank keyword is "no keyword", not an empty LIKE pattern.
        let keyword = request
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let listings = self
            .repository
            .admin_list_listings(
                context,
                request.status_filter.as_deref(),
                request.review_status_filter.as_deref(),
                request.publisher_id.as_deref(),
                keyword,
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = listings.len() > limit as usize;
        let listings: Vec<Listing> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|l| l.id.0.clone())
        } else {
            None
        };

        let listing_ids: Vec<String> = listings
            .iter()
            .map(|listing| listing.id.0.clone())
            .collect();
        let mut grants_by_listing = self
            .repository
            .find_listing_role_grants(context, &listing_ids)
            .await?;
        let enrichments = self
            .repository
            .admin_listing_enrichments(context, &listing_ids)
            .await?;
        let mut by_listing: HashMap<String, _> = enrichments
            .into_iter()
            .map(|enrichment| (enrichment.listing_id.clone(), enrichment))
            .collect();
        let records: Vec<AdminListingRecord> = listings
            .into_iter()
            .map(|listing| {
                let enrichment = by_listing.remove(&listing.id.0);
                let allowed_role_codes = grants_by_listing
                    .remove(listing.id.as_str())
                    .unwrap_or_default();
                AdminListingRecord {
                    display_name: enrichment
                        .as_ref()
                        .map(|value| value.display_name.clone())
                        .unwrap_or_else(|| listing.app_key.clone()),
                    icon_media_resource_id: enrichment
                        .as_ref()
                        .and_then(|value| value.icon_media_resource_id.clone()),
                    categories: enrichment.map(|value| value.categories).unwrap_or_default(),
                    allowed_role_codes,
                    listing,
                }
            })
            .collect();

        Ok(AdminListListingsResult::new(
            "appstore.listings.admin.list",
            records,
            next_cursor,
            has_more,
        ))
    }

    async fn admin_retrieve_listings_summary(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveListingsSummaryRequest,
    ) -> AppstoreServiceResult<AdminRetrieveListingsSummaryResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        // A blank keyword is "no keyword", exactly as in the list operation.
        let keyword = request
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let summary = self
            .repository
            .admin_listing_summary(
                context,
                request.status_filter.as_deref(),
                request.review_status_filter.as_deref(),
                request.publisher_id.as_deref(),
                keyword,
            )
            .await?;
        Ok(AdminRetrieveListingsSummaryResult::new(
            "appstore.listings.admin.summary.retrieve",
            summary,
        ))
    }

    async fn admin_retrieve_listing(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveListingRequest,
    ) -> AppstoreServiceResult<AdminRetrieveListingResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?;

        let listing = match listing {
            Some(listing) if context.organization_id == listing.organization_id => Some(listing),
            _ => None,
        };
        match listing {
            Some(listing) => {
                let listing_id = listing.id.0.clone();
                let allowed_role_codes = self
                    .repository
                    .find_listing_role_grants(context, std::slice::from_ref(&listing_id))
                    .await?
                    .remove(&listing_id)
                    .unwrap_or_default();
                let enrichment = self
                    .repository
                    .admin_listing_enrichments(context, std::slice::from_ref(&listing_id))
                    .await?
                    .into_iter()
                    .next();
                let record = AdminListingRecord {
                    display_name: enrichment
                        .as_ref()
                        .map(|value| value.display_name.clone())
                        .unwrap_or_else(|| listing.app_key.clone()),
                    icon_media_resource_id: enrichment
                        .as_ref()
                        .and_then(|value| value.icon_media_resource_id.clone()),
                    categories: enrichment.map(|value| value.categories).unwrap_or_default(),
                    allowed_role_codes,
                    listing,
                };
                Ok(AdminRetrieveListingResult::found(
                    "appstore.listings.admin.retrieve",
                    record,
                ))
            }
            None => Ok(AdminRetrieveListingResult::not_found(
                "appstore.listings.admin.retrieve",
            )),
        }
    }

    async fn admin_public_list_listings(
        &self,
        context: &AppstoreRequestContext,
        request: AdminListListingsRequest,
    ) -> AppstoreServiceResult<AdminListListingsResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let keyword = request
            .q
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());
        let listings = self
            .repository
            .list_public_listings(context, keyword, request.cursor.as_deref(), limit + 1)
            .await?;
        let has_more = listings.len() > limit as usize;
        let listings: Vec<Listing> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|l| l.id.0.clone())
        } else {
            None
        };
        let public_context = context.with_organization_id("0");
        let listing_ids: Vec<String> = listings
            .iter()
            .map(|listing| listing.id.0.clone())
            .collect();
        let mut grants_by_listing = self
            .repository
            .find_listing_role_grants(&public_context, &listing_ids)
            .await?;
        let enrichments = self
            .repository
            .admin_listing_enrichments(&public_context, &listing_ids)
            .await?;
        let mut by_listing: HashMap<String, _> = enrichments
            .into_iter()
            .map(|enrichment| (enrichment.listing_id.clone(), enrichment))
            .collect();
        let records: Vec<AdminListingRecord> = listings
            .into_iter()
            .map(|listing| {
                let enrichment = by_listing.remove(&listing.id.0);
                let allowed_role_codes = grants_by_listing
                    .remove(listing.id.as_str())
                    .unwrap_or_default();
                AdminListingRecord {
                    display_name: enrichment
                        .as_ref()
                        .map(|value| value.display_name.clone())
                        .unwrap_or_else(|| listing.app_key.clone()),
                    icon_media_resource_id: enrichment
                        .as_ref()
                        .and_then(|value| value.icon_media_resource_id.clone()),
                    categories: enrichment.map(|value| value.categories).unwrap_or_default(),
                    allowed_role_codes,
                    listing,
                }
            })
            .collect();
        Ok(AdminListListingsResult::new(
            "appstore.listings.admin.public.list",
            records,
            next_cursor,
            has_more,
        ))
    }

    async fn admin_import_public_listing(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveListingRequest,
    ) -> AppstoreServiceResult<AdminRetrieveListingResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        context.require_organization_scope()?;
        let listing = self
            .repository
            .import_public_listing(context, request.listing_id.trim())
            .await?;
        let listing_id = listing.id.0.clone();
        let allowed_role_codes = self
            .repository
            .find_listing_role_grants(context, std::slice::from_ref(&listing_id))
            .await?
            .remove(&listing_id)
            .unwrap_or_default();
        let enrichment = self
            .repository
            .admin_listing_enrichments(context, std::slice::from_ref(&listing_id))
            .await?
            .into_iter()
            .next();
        let record = AdminListingRecord {
            display_name: enrichment
                .as_ref()
                .map(|value| value.display_name.clone())
                .unwrap_or_else(|| listing.app_key.clone()),
            icon_media_resource_id: enrichment
                .as_ref()
                .and_then(|value| value.icon_media_resource_id.clone()),
            categories: enrichment.map(|value| value.categories).unwrap_or_default(),
            allowed_role_codes,
            listing,
        };
        Ok(AdminRetrieveListingResult::found(
            "appstore.listings.admin.public.import",
            record,
        ))
    }

    async fn admin_update_visibility(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateListingVisibilityRequest,
    ) -> AppstoreServiceResult<AdminUpdateListingVisibilityResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let listing_id = ListingId::new(&request.listing_id);

        let mut listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;

        if context.organization_id != listing.organization_id {
            return Err(AppstoreServiceError::NotFound(format!(
                "Listing not found: {}",
                request.listing_id
            )));
        }

        if listing.deleted_at.is_some() {
            return Err(AppstoreServiceError::InvalidState(
                "Cannot update visibility of a deleted listing".to_string(),
            ));
        }

        let new_visibility = StorefrontVisibility::from_str(&request.storefront_visibility)
            .ok_or_else(|| {
                AppstoreServiceError::ValidationFailed(format!(
                    "Invalid storefront visibility: {}",
                    request.storefront_visibility
                ))
            })?;

        let was_indexed = Self::listing_is_search_indexed(&listing);
        listing.storefront_visibility = new_visibility;
        listing.version += 1;
        listing.updated_at = Utc::now();

        self.repository.update_listing(context, &listing).await?;

        if was_indexed && listing.storefront_visibility == StorefrontVisibility::Hidden {
            self.project_search_remove(&listing).await;
        }

        Ok(AdminUpdateListingVisibilityResult::updated(
            "appstore.listings.admin.visibility.update",
            listing,
        ))
    }

    async fn retrieve_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<ListingVisibilityPolicyResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        Self::require_tenant_visibility_policy_scope(context)?;
        let policy = self
            .repository
            .find_listing_visibility_policy(context)
            .await?;
        Ok(ListingVisibilityPolicyResult::new(
            "appstore.catalog.visibilityPolicy.retrieve",
            policy,
        ))
    }

    async fn update_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateListingVisibilityPolicyRequest,
    ) -> AppstoreServiceResult<ListingVisibilityPolicyResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        Self::require_tenant_visibility_policy_scope(context)?;
        if request.expected_version <= 0 {
            return Err(AppstoreServiceError::ValidationFailed(
                "expectedVersion must be a positive decimal string".to_string(),
            ));
        }
        let policy = self
            .repository
            .update_listing_visibility_policy(
                context,
                request.expected_version,
                request.role_restriction_enabled,
            )
            .await?;
        Ok(ListingVisibilityPolicyResult::new(
            "appstore.catalog.visibilityPolicy.update",
            policy,
        ))
    }

    async fn update_listing_role_grants(
        &self,
        context: &AppstoreRequestContext,
        request: UpdateListingRoleGrantsRequest,
    ) -> AppstoreServiceResult<UpdateListingRoleGrantsResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let listing_id = ListingId::new(&request.listing_id);
        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        if listing.deleted_at.is_some() {
            return Err(AppstoreServiceError::NotFound(format!(
                "Listing not found: {}",
                request.listing_id
            )));
        }
        if listing.organization_id != context.organization_id {
            return Err(AppstoreServiceError::NotFound(format!(
                "Listing not found: {}",
                request.listing_id
            )));
        }
        if listing.version != request.expected_version {
            return Err(AppstoreServiceError::Conflict(format!(
                "Listing version mismatch: expected {}, current {}",
                request.expected_version, listing.version
            )));
        }
        let role_codes = normalize_listing_role_codes(&request.allowed_role_codes)?;
        let new_version = self
            .repository
            .replace_listing_role_grants(
                context,
                &listing_id,
                request.expected_version,
                &role_codes,
            )
            .await?;
        let mut listing = listing;
        listing.version = new_version;
        listing.updated_at = Utc::now();
        Ok(UpdateListingRoleGrantsResult::updated(
            "appstore.listings.admin.roleGrants.update",
            listing,
            role_codes,
        ))
    }

    async fn admin_update_status(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateListingStatusRequest,
    ) -> AppstoreServiceResult<AdminUpdateListingStatusResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let listing_id = ListingId::new(&request.listing_id);

        let mut listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;

        if context.organization_id != listing.organization_id {
            return Err(AppstoreServiceError::NotFound(format!(
                "Listing not found: {}",
                request.listing_id
            )));
        }

        if listing.deleted_at.is_some() {
            return Err(AppstoreServiceError::InvalidState(
                "Cannot change the status of a deleted listing".to_string(),
            ));
        }

        let target = ListingStatus::from_str(&request.listing_status).ok_or_else(|| {
            AppstoreServiceError::ValidationFailed(format!(
                "Invalid listing status: {}",
                request.listing_status
            ))
        })?;
        if !matches!(
            target,
            ListingStatus::Active | ListingStatus::Suspended | ListingStatus::Delisted
        ) {
            return Err(AppstoreServiceError::ValidationFailed(
                "Operators may only reinstate, suspend, or delist a listing".to_string(),
            ));
        }

        // Repeating the current status is an idempotent success: a retried
        // console action must not append a second ledger row.
        if listing.listing_status == target {
            return Ok(AdminUpdateListingStatusResult::updated(
                "appstore.listings.admin.status.update",
                listing,
            ));
        }

        let now = Utc::now();
        let from_status = listing.listing_status.as_str().to_string();
        let was_indexed = Self::listing_is_search_indexed(&listing);

        match target {
            ListingStatus::Active => {
                if listing.listing_status == ListingStatus::Draft {
                    return Err(AppstoreServiceError::InvalidState(
                        "A draft listing is published by moderation approval, not by an operator"
                            .to_string(),
                    ));
                }
                listing.listing_status = ListingStatus::Active;
                listing.delisted_at = None;
                // Reinstate onto the storefront: a hidden listing that is active
                // again would otherwise stay invisible with no visible reason.
                if listing.storefront_visibility == StorefrontVisibility::Hidden {
                    listing.storefront_visibility = StorefrontVisibility::Visible;
                }
                if listing.published_at.is_none() {
                    listing.published_at = Some(now);
                }
            }
            ListingStatus::Suspended | ListingStatus::Delisted => {
                // A takedown without a recorded reason is not auditable, so the
                // reason is required at the boundary rather than optional.
                if blank(&request.reason_code) && blank(&request.reason_detail) {
                    return Err(AppstoreServiceError::ValidationFailed(
                        "A reason is required to suspend or delist a listing".to_string(),
                    ));
                }
                listing.listing_status = target.clone();
                listing.delisted_at = Some(now);
                listing.storefront_visibility = StorefrontVisibility::Hidden;
            }
            _ => unreachable!("target status was filtered above"),
        }

        listing.version += 1;
        listing.updated_at = now;

        let action = OperatorActionDraft::new(
            action_code::LISTING_STATUS_UPDATE,
            target_type::LISTING,
            listing.id.as_str(),
            context.user_id.as_str(),
        )
        .with_reason(request.reason_code.clone(), request.reason_detail.clone())
        .with_correlation(Some(context.request_id.clone()), context.trace_id.clone())
        .with_payload(
            serde_json::json!({
                "fromStatus": from_status,
                "toStatus": target.as_str(),
            })
            .to_string(),
        )
        .into_action(now);

        self.repository
            .update_listing_with_operator_action(context, &listing, &action)
            .await?;

        if was_indexed && !Self::listing_is_search_indexed(&listing) {
            self.project_search_remove(&listing).await;
        } else if !was_indexed && Self::listing_is_search_indexed(&listing) {
            self.project_search_upsert(context, &listing).await;
        }

        Ok(AdminUpdateListingStatusResult::updated(
            "appstore.listings.admin.status.update",
            listing,
        ))
    }

    async fn public_retrieve_listing(
        &self,
        context: &AppstoreRequestContext,
        request: PublicRetrieveListingRequest,
    ) -> AppstoreServiceResult<PublicRetrieveListingResult> {
        let listing = self
            .repository
            .find_listing_by_slug(context, &context.tenant_id, &request.listing_slug)
            .await?;

        match listing {
            Some(listing) if listing.is_visible() => {
                if self
                    .repository
                    .listing_role_visibility_allows(context, &listing)
                    .await?
                {
                    Ok(PublicRetrieveListingResult::found(
                        "appstore.listings.public.retrieve",
                        listing,
                    ))
                } else {
                    Ok(PublicRetrieveListingResult::not_found(
                        "appstore.listings.public.retrieve",
                    ))
                }
            }
            _ => Ok(PublicRetrieveListingResult::not_found(
                "appstore.listings.public.retrieve",
            )),
        }
    }

    async fn list_release_history(
        &self,
        context: &AppstoreRequestContext,
        request: ListListingReleaseHistoryRequest,
    ) -> AppstoreServiceResult<ListListingReleaseHistoryResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_read_access(context, &listing).await?;

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let releases = self
            .repository
            .find_release_history_by_listing(
                context,
                &listing_id,
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = releases.len() > limit as usize;
        let releases: Vec<serde_json::Value> = releases.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            releases
                .last()
                .and_then(|r| r.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
        } else {
            None
        };

        Ok(ListListingReleaseHistoryResult::new(
            "appstore.listings.releases.history.list",
            releases,
            next_cursor,
            has_more,
        ))
    }

    async fn list_similar_listings(
        &self,
        context: &AppstoreRequestContext,
        request: ListSimilarListingsRequest,
    ) -> AppstoreServiceResult<ListSimilarListingsResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_read_access(context, &listing).await?;

        let primary_category_id = listing.primary_category_id.as_deref().ok_or_else(|| {
            AppstoreServiceError::ValidationFailed(
                "Listing has no primary category for similarity lookup".to_string(),
            )
        })?;

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let listings = self
            .repository
            .find_similar_listings(
                context,
                &listing_id,
                primary_category_id,
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = listings.len() > limit as usize;
        let listings: Vec<Listing> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|l| l.id.as_str().to_string())
        } else {
            None
        };

        Ok(ListSimilarListingsResult::new(
            "appstore.listings.similar.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn list_developer_other_listings(
        &self,
        context: &AppstoreRequestContext,
        request: ListDeveloperOtherListingsRequest,
    ) -> AppstoreServiceResult<ListDeveloperOtherListingsResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?
            .ok_or_else(|| {
                AppstoreServiceError::NotFound(format!("Listing not found: {}", request.listing_id))
            })?;
        self.ensure_listing_read_access(context, &listing).await?;

        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let listings = self
            .repository
            .find_developer_other_listings(
                context,
                &listing_id,
                listing.publisher_id.as_str(),
                request.cursor.as_deref(),
                limit + 1,
            )
            .await?;

        let has_more = listings.len() > limit as usize;
        let listings: Vec<Listing> = listings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            listings.last().map(|l| l.id.as_str().to_string())
        } else {
            None
        };

        Ok(ListDeveloperOtherListingsResult::new(
            "appstore.listings.developerOther.list",
            listings,
            next_cursor,
            has_more,
        ))
    }

    async fn retrieve_listing_editorial(
        &self,
        context: &AppstoreRequestContext,
        request: RetrieveListingEditorialRequest,
    ) -> AppstoreServiceResult<RetrieveListingEditorialResult> {
        let listing_id = ListingId::new(&request.listing_id);

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?;

        match listing {
            Some(listing) => {
                self.ensure_listing_read_access(context, &listing).await?;
                let (editorial_highlight, collection_editorial_note) = self
                    .repository
                    .find_listing_editorial(context, &listing_id, &listing.default_locale)
                    .await?;

                Ok(RetrieveListingEditorialResult::found(
                    "appstore.listings.editorial.retrieve",
                    ListingEditorialContent {
                        editorial_highlight,
                        collection_editorial_note,
                    },
                ))
            }
            None => Ok(RetrieveListingEditorialResult::not_found(
                "appstore.listings.editorial.retrieve",
            )),
        }
    }

    async fn ratings_list(
        &self,
        context: &AppstoreRequestContext,
        request: RatingsListRequest,
    ) -> AppstoreServiceResult<RatingsListResult> {
        let listing_id = ListingId::new(&request.listing_id);
        let limit = request.page_size.unwrap_or(20).clamp(1, 200);
        let ratings = self
            .repository
            .find_ratings(context, &listing_id, request.cursor.as_deref(), limit + 1)
            .await?;

        let has_more = ratings.len() > limit as usize;
        let ratings: Vec<ListingRating> = ratings.into_iter().take(limit as usize).collect();
        let next_cursor = if has_more {
            ratings.last().map(|rating| rating.id.clone())
        } else {
            None
        };

        Ok(RatingsListResult::new(
            "appstore.listings.ratings.list",
            ratings,
            next_cursor,
            has_more,
        ))
    }

    async fn rating_update(
        &self,
        context: &AppstoreRequestContext,
        request: RatingUpdateRequest,
    ) -> AppstoreServiceResult<RatingUpdateResult> {
        if !(1..=5).contains(&request.rating) {
            return Err(AppstoreServiceError::ValidationFailed(
                "Rating must be between 1 and 5".to_string(),
            ));
        }
        let listing_id = ListingId::new(&request.listing_id);
        if context.user_id.trim().is_empty() {
            return Err(AppstoreServiceError::PermissionDenied(
                "Authenticated user is required to rate a listing".to_string(),
            ));
        }
        let user_id = context.user_id.clone();

        let listing = self
            .repository
            .find_listing_by_id(context, &listing_id)
            .await?;
        if listing.is_none() {
            return Err(AppstoreServiceError::NotFound(format!(
                "Listing {} not found",
                request.listing_id
            )));
        }

        let now = chrono::Utc::now();
        let rating = ListingRating {
            id: uuid::Uuid::new_v4().to_string(),
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            listing_id: listing_id.clone(),
            user_id,
            rating: request.rating,
            title: request.title.clone(),
            created_at: now,
            updated_at: now,
        };
        self.repository.upsert_rating(context, &rating).await?;
        self.repository
            .recompute_listing_rating_stats(context, &listing_id)
            .await?;

        Ok(RatingUpdateResult::new(
            "appstore.listings.ratings.update",
            rating,
        ))
    }

    async fn admin_retrieve_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        request: AdminRetrieveAppDownloadProfileRequest,
    ) -> AppstoreServiceResult<AdminRetrieveAppDownloadProfileResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let app_id = request.app_id.trim();
        if app_id.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "app_id is required".to_string(),
            ));
        }
        if self
            .repository
            .find_app_distribution(context, app_id)
            .await?
            .is_none()
        {
            return Err(AppstoreServiceError::NotFound(format!(
                "Application not found: {app_id}"
            )));
        }

        let profile = self
            .repository
            .find_app_download_profile(context, app_id)
            .await?;
        Ok(match profile {
            Some(profile) => AdminRetrieveAppDownloadProfileResult::found(
                "appstore.applications.downloadProfile.retrieve",
                profile,
            ),
            None => AdminRetrieveAppDownloadProfileResult::empty(
                "appstore.applications.downloadProfile.retrieve",
            ),
        })
    }

    async fn admin_update_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        request: AdminUpdateAppDownloadProfileRequest,
    ) -> AppstoreServiceResult<AdminUpdateAppDownloadProfileResult> {
        Self::require_scope(context, "appstore.listings.admin")?;
        let app_id = request.app_id.trim();
        if app_id.is_empty() {
            return Err(AppstoreServiceError::ValidationFailed(
                "app_id is required".to_string(),
            ));
        }
        let actor_id = Self::require_user_id(context)?;

        // The profile is a projection of an existing catalog application. This
        // existence check keeps an orphan profile from being created for a
        // typo'd id, because the table declares no foreign key.
        if self
            .repository
            .find_app_distribution(context, app_id)
            .await?
            .is_none()
        {
            return Err(AppstoreServiceError::NotFound(format!(
                "Application not found: {app_id}"
            )));
        }

        let mobile_app_qr_url =
            normalize_download_target("mobileAppQrUrl", request.mobile_app_qr_url.as_ref())?;
        let miniprogram_qr_url =
            normalize_download_target("miniprogramQrUrl", request.miniprogram_qr_url.as_ref())?;
        let miniprogram_platform_code =
            normalize_miniprogram_platform_code(request.miniprogram_platform_code.as_ref())?;
        if miniprogram_platform_code.is_some() && miniprogram_qr_url.is_none() {
            return Err(AppstoreServiceError::ValidationFailed(
                "miniprogramPlatformCode requires miniprogramQrUrl".to_string(),
            ));
        }

        let existing = self
            .repository
            .find_app_download_profile(context, app_id)
            .await?;
        let now = Utc::now();
        let (id, created_at, version) = match existing {
            Some(profile) => (profile.id, profile.created_at, profile.version + 1),
            None => (Uuid::new_v4().to_string(), now, 1),
        };
        let profile = AppDownloadProfile {
            id,
            tenant_id: context.tenant_id.clone(),
            organization_id: context.organization_id.clone(),
            app_id: app_id.to_string(),
            mobile_app_qr_url,
            miniprogram_qr_url,
            miniprogram_platform_code,
            updated_by: Some(actor_id),
            version,
            created_at,
            updated_at: now,
        };
        self.repository
            .upsert_app_download_profile(context, &profile)
            .await?;

        Ok(AdminUpdateAppDownloadProfileResult::updated(
            "appstore.applications.downloadProfile.update",
            profile,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::provider::AppReference;

    fn sample_reference() -> AppReference {
        AppReference {
            app_id: "app-1".to_string(),
            app_key: "key-1".to_string(),
            display_name: "Sample App".to_string(),
            manifest_snapshot: serde_json::Value::Null,
        }
    }

    #[test]
    fn validate_app_binding_accepts_matching_ids() {
        validate_app_binding(&sample_reference(), "app-1", "key-1").expect("binding ok");
    }

    #[test]
    fn validate_app_binding_rejects_mismatched_key() {
        let error =
            validate_app_binding(&sample_reference(), "app-1", "wrong-key").expect_err("mismatch");
        assert!(matches!(error, AppstoreServiceError::ValidationFailed(_)));
    }
}
