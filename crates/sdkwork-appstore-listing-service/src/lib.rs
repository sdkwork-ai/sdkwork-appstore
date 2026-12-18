//! App Store listing service boundary.

pub mod context;
pub mod domain;
pub mod error;
pub mod ports;
pub mod service;
pub mod visibility;

pub use context::AppstoreRequestContext;
pub use domain::commands::{
    AdminListListingsRequest, AdminRetrieveAppDownloadProfileRequest, AdminRetrieveListingRequest,
    AdminRetrieveListingsSummaryRequest, AdminUpdateAppDownloadProfileRequest,
    AdminUpdateListingStatusRequest, AdminUpdateListingVisibilityRequest,
    AttachListingMediaRequest, BindListingCategoriesRequest, CreateListingRequest,
    CreateListingSubmissionRequest, ListListingMediaRequest, ListListingReleasesRequest,
    ListPublisherListingsRequest, ListingOperationRequest, PublicRetrieveListingRequest,
    RemoveListingMediaRequest, RetrieveListingRequest, UpdateListingRequest,
    UpdateListingRoleGrantsRequest, UpdateListingVisibilityPolicyRequest,
    UpdateRegionalAvailabilityRequest, UpsertListingLocalizationRequest,
};
pub use domain::models::{
    AdminListingCategory, AdminListingEnrichment, AdminListingRecord, AdminListingSummary,
    AppDownloadProfile, Listing, ListingCategoryBinding, ListingId, ListingLocalization,
    ListingMedia, ListingStatus, ListingSubmission, ListingType, MediaRole, PricingModel,
    RegionalAvailability, ReviewStatus, StorefrontVisibility, SubmissionStatus, SubmissionType,
};
pub use domain::results::{
    AdminListListingsResult, AdminRetrieveAppDownloadProfileResult, AdminRetrieveListingResult,
    AdminRetrieveListingsSummaryResult, AdminUpdateAppDownloadProfileResult,
    AdminUpdateListingStatusResult, AdminUpdateListingVisibilityResult, AttachListingMediaResult,
    BindListingCategoriesResult, CreateListingResult, CreateListingSubmissionResult,
    ListListingMediaResult, ListListingReleasesResult, ListPublisherListingsResult,
    ListingOperationResult, ListingVisibilityPolicyResult, PublicRetrieveListingResult,
    RemoveListingMediaResult, RetrieveListingResult, UpdateListingResult,
    UpdateListingRoleGrantsResult, UpdateRegionalAvailabilityResult,
    UpsertListingLocalizationResult,
};
pub use error::{AppstoreServiceError, AppstoreServiceResult};
pub use ports::repository::ListingRepositoryPort;
pub use service::listing_service::{ListingOperations, ListingService};
pub use visibility::{
    normalize_listing_role_codes, role_code_is_valid, ListingRoleGrants, ListingVisibilityPolicy,
    LISTING_ROLE_CODE_MAX_LEN, MAX_LISTING_VISIBILITY_ROLE_GRANTS,
};

pub const CAPABILITY: &str = "listing";

pub fn capability_name() -> &'static str {
    CAPABILITY
}
