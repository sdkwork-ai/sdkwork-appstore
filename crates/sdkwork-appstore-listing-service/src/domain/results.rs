//! Listing operation results.

use serde::{Deserialize, Serialize};

use super::models::{
    AdminListingRecord, AdminListingSummary, Listing, ListingCategoryBinding, ListingLocalization,
    ListingMedia, ListingSubmission, RegionalAvailability,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListingOperationResult {
    pub operation_id: &'static str,
    pub accepted: bool,
}

impl ListingOperationResult {
    pub fn accepted(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            accepted: true,
        }
    }

    pub fn rejected(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            accepted: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrieveListingResult {
    pub operation_id: &'static str,
    pub listing: Option<Listing>,
}

impl RetrieveListingResult {
    pub fn found(operation_id: &'static str, listing: Listing) -> Self {
        Self {
            operation_id,
            listing: Some(listing),
        }
    }

    pub fn not_found(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            listing: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateListingResult {
    pub operation_id: &'static str,
    pub listing: Listing,
}

impl CreateListingResult {
    pub fn created(operation_id: &'static str, listing: Listing) -> Self {
        Self {
            operation_id,
            listing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateListingResult {
    pub operation_id: &'static str,
    pub listing: Listing,
}

impl UpdateListingResult {
    pub fn updated(operation_id: &'static str, listing: Listing) -> Self {
        Self {
            operation_id,
            listing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpsertListingLocalizationResult {
    pub operation_id: &'static str,
    pub localization: ListingLocalization,
}

impl UpsertListingLocalizationResult {
    pub fn upserted(operation_id: &'static str, localization: ListingLocalization) -> Self {
        Self {
            operation_id,
            localization,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListListingMediaResult {
    pub operation_id: &'static str,
    pub media: Vec<ListingMedia>,
}

impl ListListingMediaResult {
    pub fn new(operation_id: &'static str, media: Vec<ListingMedia>) -> Self {
        Self {
            operation_id,
            media,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttachListingMediaResult {
    pub operation_id: &'static str,
    pub media: ListingMedia,
}

impl AttachListingMediaResult {
    pub fn attached(operation_id: &'static str, media: ListingMedia) -> Self {
        Self {
            operation_id,
            media,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoveListingMediaResult {
    pub operation_id: &'static str,
    pub removed: bool,
}

impl RemoveListingMediaResult {
    pub fn removed(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            removed: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BindListingCategoriesResult {
    pub operation_id: &'static str,
    pub listing: Listing,
    pub bindings: Vec<ListingCategoryBinding>,
}

impl BindListingCategoriesResult {
    pub fn bound(
        operation_id: &'static str,
        listing: Listing,
        bindings: Vec<ListingCategoryBinding>,
    ) -> Self {
        Self {
            operation_id,
            listing,
            bindings,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateRegionalAvailabilityResult {
    pub operation_id: &'static str,
    pub availabilities: Vec<RegionalAvailability>,
}

impl UpdateRegionalAvailabilityResult {
    pub fn updated(operation_id: &'static str, availabilities: Vec<RegionalAvailability>) -> Self {
        Self {
            operation_id,
            availabilities,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListPublisherListingsResult {
    pub operation_id: &'static str,
    pub listings: Vec<Listing>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl ListPublisherListingsResult {
    pub fn new(
        operation_id: &'static str,
        listings: Vec<Listing>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            listings,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListListingReleasesResult {
    pub operation_id: &'static str,
    pub releases: Vec<serde_json::Value>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl ListListingReleasesResult {
    pub fn new(
        operation_id: &'static str,
        releases: Vec<serde_json::Value>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            releases,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateListingSubmissionResult {
    pub operation_id: &'static str,
    pub submission: ListingSubmission,
}

impl CreateListingSubmissionResult {
    pub fn created(operation_id: &'static str, submission: ListingSubmission) -> Self {
        Self {
            operation_id,
            submission,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyModerationDecisionResult {
    pub operation_id: &'static str,
    pub listing: Listing,
    pub submission: ListingSubmission,
}

impl ApplyModerationDecisionResult {
    pub fn applied(
        operation_id: &'static str,
        listing: Listing,
        submission: ListingSubmission,
    ) -> Self {
        Self {
            operation_id,
            listing,
            submission,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminListListingsResult {
    pub operation_id: &'static str,
    pub listings: Vec<AdminListingRecord>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl AdminListListingsResult {
    pub fn new(
        operation_id: &'static str,
        listings: Vec<AdminListingRecord>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            listings,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminRetrieveListingsSummaryResult {
    pub operation_id: &'static str,
    pub summary: AdminListingSummary,
}

impl AdminRetrieveListingsSummaryResult {
    pub fn new(operation_id: &'static str, summary: AdminListingSummary) -> Self {
        Self {
            operation_id,
            summary,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminRetrieveListingResult {
    pub operation_id: &'static str,
    pub listing: Option<AdminListingRecord>,
}

impl AdminRetrieveListingResult {
    pub fn found(operation_id: &'static str, listing: AdminListingRecord) -> Self {
        Self {
            operation_id,
            listing: Some(listing),
        }
    }

    pub fn not_found(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            listing: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdateListingVisibilityResult {
    pub operation_id: &'static str,
    pub listing: Listing,
}

impl AdminUpdateListingVisibilityResult {
    pub fn updated(operation_id: &'static str, listing: Listing) -> Self {
        Self {
            operation_id,
            listing,
        }
    }
}

/// Tenant listing role-visibility policy read/update result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListingVisibilityPolicyResult {
    pub operation_id: &'static str,
    pub policy: crate::visibility::ListingVisibilityPolicy,
}

impl ListingVisibilityPolicyResult {
    pub fn new(
        operation_id: &'static str,
        policy: crate::visibility::ListingVisibilityPolicy,
    ) -> Self {
        Self {
            operation_id,
            policy,
        }
    }
}

/// Result of replacing one listing's role grants (same transaction as the
/// denormalized `role_restricted` flag and the optimistic version bump).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateListingRoleGrantsResult {
    pub operation_id: &'static str,
    pub listing: Listing,
    pub allowed_role_codes: Vec<String>,
}

impl UpdateListingRoleGrantsResult {
    pub fn updated(
        operation_id: &'static str,
        listing: Listing,
        allowed_role_codes: Vec<String>,
    ) -> Self {
        Self {
            operation_id,
            listing,
            allowed_role_codes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdateListingStatusResult {
    pub operation_id: &'static str,
    pub listing: Listing,
}

impl AdminUpdateListingStatusResult {
    pub fn updated(operation_id: &'static str, listing: Listing) -> Self {
        Self {
            operation_id,
            listing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicRetrieveListingResult {
    pub operation_id: &'static str,
    pub listing: Option<Listing>,
}

impl PublicRetrieveListingResult {
    pub fn found(operation_id: &'static str, listing: Listing) -> Self {
        Self {
            operation_id,
            listing: Some(listing),
        }
    }

    pub fn not_found(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            listing: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BootstrapPublisherAppResult {
    pub operation_id: &'static str,
    pub app: crate::domain::models::StoreApp,
    pub listing: Listing,
}

impl BootstrapPublisherAppResult {
    pub fn created(
        operation_id: &'static str,
        app: crate::domain::models::StoreApp,
        listing: Listing,
    ) -> Self {
        Self {
            operation_id,
            app,
            listing,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListListingReleaseHistoryResult {
    pub operation_id: &'static str,
    pub releases: Vec<serde_json::Value>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl ListListingReleaseHistoryResult {
    pub fn new(
        operation_id: &'static str,
        releases: Vec<serde_json::Value>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            releases,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListSimilarListingsResult {
    pub operation_id: &'static str,
    pub listings: Vec<Listing>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl ListSimilarListingsResult {
    pub fn new(
        operation_id: &'static str,
        listings: Vec<Listing>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            listings,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListDeveloperOtherListingsResult {
    pub operation_id: &'static str,
    pub listings: Vec<Listing>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl ListDeveloperOtherListingsResult {
    pub fn new(
        operation_id: &'static str,
        listings: Vec<Listing>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            listings,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListingEditorialContent {
    pub editorial_highlight: Option<String>,
    pub collection_editorial_note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrieveListingEditorialResult {
    pub operation_id: &'static str,
    pub editorial: Option<ListingEditorialContent>,
}

impl RetrieveListingEditorialResult {
    pub fn found(operation_id: &'static str, editorial: ListingEditorialContent) -> Self {
        Self {
            operation_id,
            editorial: Some(editorial),
        }
    }

    pub fn not_found(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            editorial: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RatingsListResult {
    pub operation_id: &'static str,
    pub ratings: Vec<crate::domain::models::ListingRating>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

impl RatingsListResult {
    pub fn new(
        operation_id: &'static str,
        ratings: Vec<crate::domain::models::ListingRating>,
        next_cursor: Option<String>,
        has_more: bool,
    ) -> Self {
        Self {
            operation_id,
            ratings,
            next_cursor,
            has_more,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RatingUpdateResult {
    pub operation_id: &'static str,
    pub rating: crate::domain::models::ListingRating,
}

impl RatingUpdateResult {
    pub fn new(operation_id: &'static str, rating: crate::domain::models::ListingRating) -> Self {
        Self {
            operation_id,
            rating,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminRetrieveAppDownloadProfileResult {
    pub operation_id: &'static str,
    /// `None` when the application has no stored profile at all.
    pub profile: Option<crate::domain::models::AppDownloadProfile>,
}

impl AdminRetrieveAppDownloadProfileResult {
    pub fn found(
        operation_id: &'static str,
        profile: crate::domain::models::AppDownloadProfile,
    ) -> Self {
        Self {
            operation_id,
            profile: Some(profile),
        }
    }

    pub fn empty(operation_id: &'static str) -> Self {
        Self {
            operation_id,
            profile: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminUpdateAppDownloadProfileResult {
    pub operation_id: &'static str,
    pub profile: crate::domain::models::AppDownloadProfile,
}

impl AdminUpdateAppDownloadProfileResult {
    pub fn updated(
        operation_id: &'static str,
        profile: crate::domain::models::AppDownloadProfile,
    ) -> Self {
        Self {
            operation_id,
            profile,
        }
    }
}
