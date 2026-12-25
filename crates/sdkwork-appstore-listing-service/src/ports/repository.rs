//! Repository port for listing use cases.

use crate::context::AppstoreRequestContext;
use crate::domain::models::{
    AdminListingEnrichment, AdminListingSummary, AppDownloadProfile, Listing,
    ListingCategoryBinding, ListingId, ListingLocalization, ListingMedia, ListingSubmission,
    RegionalAvailability, StoreApp,
};
use crate::error::AppstoreServiceResult;
use crate::visibility::ListingVisibilityPolicy;
use sdkwork_appstore_authorization::operator_action::OperatorAction;
use std::collections::HashMap;

/// Distribution projection of one app (`appstore_application`) resolving the
/// acquisition mode: raw platform codes plus the direct-open URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDistribution {
    pub platforms: Vec<String>,
    pub access_url: Option<String>,
}

#[async_trait::async_trait]
pub trait ListingRepositoryPort: Send + Sync {
    async fn find_listing_by_id(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> AppstoreServiceResult<Option<Listing>>;

    /// Distribution projection of one app (`appstore_application`): raw platform
    /// codes plus the direct-open URL resolving the acquisition mode.
    async fn find_app_distribution(
        &self,
        context: &AppstoreRequestContext,
        app_id: &str,
    ) -> AppstoreServiceResult<Option<AppDistribution>>;

    /// Operator download profile of one application, when a row exists.
    ///
    /// One row per `(tenant_id, app_id)`; a seed-backfilled profile is a real
    /// row, so a `None` result means "never written and never seeded".
    async fn find_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        app_id: &str,
    ) -> AppstoreServiceResult<Option<AppDownloadProfile>>;

    /// Insert or replace the operator download profile of one application.
    ///
    /// The write is scoped to the caller's tenant and app id; the unique key on
    /// `(tenant_id, app_id)` is the aggregate boundary.
    async fn upsert_app_download_profile(
        &self,
        context: &AppstoreRequestContext,
        profile: &AppDownloadProfile,
    ) -> AppstoreServiceResult<()>;

    /// Moderation approval publishes the reviewed release: transitions any
    /// non-retired release to `published` and stamps `published_at`. Returns
    /// whether a release row transitioned.
    async fn publish_release(
        &self,
        context: &AppstoreRequestContext,
        release_id: &str,
    ) -> AppstoreServiceResult<bool>;

    async fn find_listing_by_slug(
        &self,
        context: &AppstoreRequestContext,
        tenant_id: &str,
        listing_slug: &str,
    ) -> AppstoreServiceResult<Option<Listing>>;

    async fn find_listing_by_app_id(
        &self,
        context: &AppstoreRequestContext,
        app_id: &str,
    ) -> AppstoreServiceResult<Option<Listing>>;

    /// Returns the caller's role for a publisher (owner or accepted member)
    /// when the subject has publisher access; `None` otherwise.
    async fn find_publisher_member_role(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        user_id: &str,
    ) -> AppstoreServiceResult<Option<String>>;

    async fn find_listings_by_publisher(
        &self,
        context: &AppstoreRequestContext,
        publisher_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Listing>>;

    async fn insert_listing(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> AppstoreServiceResult<()>;

    async fn update_listing(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> AppstoreServiceResult<()>;

    /// Applies one operator-owned listing transition and appends its ledger row
    /// in the same transaction.
    ///
    /// The ledger row is the only record of the acting operator and the reason,
    /// so a state change must never commit without it.
    async fn update_listing_with_operator_action(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
        action: &OperatorAction,
    ) -> AppstoreServiceResult<()>;

    async fn find_localization(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        locale: &str,
    ) -> AppstoreServiceResult<Option<ListingLocalization>>;

    async fn upsert_localization(
        &self,
        context: &AppstoreRequestContext,
        localization: &ListingLocalization,
    ) -> AppstoreServiceResult<()>;

    async fn find_media_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> AppstoreServiceResult<Vec<ListingMedia>>;

    async fn find_media_by_id(
        &self,
        context: &AppstoreRequestContext,
        media_id: &str,
    ) -> AppstoreServiceResult<Option<ListingMedia>>;

    async fn insert_media(
        &self,
        context: &AppstoreRequestContext,
        media: &ListingMedia,
    ) -> AppstoreServiceResult<()>;

    async fn delete_media(
        &self,
        context: &AppstoreRequestContext,
        media_id: &str,
    ) -> AppstoreServiceResult<()>;

    async fn find_category_bindings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> AppstoreServiceResult<Vec<ListingCategoryBinding>>;

    async fn replace_category_bindings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        bindings: &[ListingCategoryBinding],
    ) -> AppstoreServiceResult<()>;

    async fn find_regional_availability(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> AppstoreServiceResult<Vec<RegionalAvailability>>;

    async fn replace_regional_availability(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        availabilities: &[RegionalAvailability],
    ) -> AppstoreServiceResult<()>;

    async fn find_releases_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        cursor: Option<&str>,
        limit: i32,
        // Public reads only ever see `published` releases; the publisher view
        // also carries draft/approved/retired management states.
        published_only: bool,
    ) -> AppstoreServiceResult<Vec<serde_json::Value>>;

    async fn insert_submission(
        &self,
        context: &AppstoreRequestContext,
        submission: &ListingSubmission,
    ) -> AppstoreServiceResult<()>;

    async fn find_submission_by_id(
        &self,
        context: &AppstoreRequestContext,
        submission_id: &str,
    ) -> AppstoreServiceResult<Option<ListingSubmission>>;

    async fn update_submission(
        &self,
        context: &AppstoreRequestContext,
        submission: &ListingSubmission,
    ) -> AppstoreServiceResult<()>;

    async fn find_submissions_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> AppstoreServiceResult<Vec<ListingSubmission>>;

    async fn admin_list_listings(
        &self,
        context: &AppstoreRequestContext,
        status_filter: Option<&str>,
        review_status_filter: Option<&str>,
        publisher_id: Option<&str>,
        // Case-insensitive keyword over slug, listing number, and app key.
        q: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Listing>>;

    /// Tenant-global public-market listing page (`organization_id = 0`, active,
    /// non-deleted) with optional keyword search.
    async fn list_public_listings(
        &self,
        context: &AppstoreRequestContext,
        q: Option<&str>,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Listing>>;

    /// Clone one tenant-global public listing (and its release/artifact/media/
    /// category bindings) into the caller's organization.
    async fn import_public_listing(
        &self,
        context: &AppstoreRequestContext,
        public_listing_id: &str,
    ) -> AppstoreServiceResult<Listing>;

    /// Counters over every listing in the caller's resolved tenant/organization
    /// scope that matches the same filters as [`Self::admin_list_listings`].
    async fn admin_listing_summary(
        &self,
        context: &AppstoreRequestContext,
        status_filter: Option<&str>,
        review_status_filter: Option<&str>,
        publisher_id: Option<&str>,
        q: Option<&str>,
    ) -> AppstoreServiceResult<AdminListingSummary>;

    /// Joined display name, icon, and category bindings for operator rows.
    ///
    /// The operator inventory is a read projection over several tables; this
    /// method resolves them in one query for the page that was just read so the
    /// list never issues one request per row from the browser.
    async fn admin_listing_enrichments(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: &[String],
    ) -> AppstoreServiceResult<Vec<AdminListingEnrichment>>;

    async fn find_app_by_key(
        &self,
        context: &AppstoreRequestContext,
        app_key: &str,
    ) -> AppstoreServiceResult<Option<StoreApp>>;

    async fn bootstrap_app_and_listing(
        &self,
        context: &AppstoreRequestContext,
        app: &StoreApp,
        listing: &Listing,
    ) -> AppstoreServiceResult<()>;

    async fn find_release_history_by_listing(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<serde_json::Value>>;

    async fn find_similar_listings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        primary_category_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Listing>>;

    async fn find_developer_other_listings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        publisher_id: &str,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<Listing>>;

    async fn find_listing_editorial(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        default_locale: &str,
    ) -> AppstoreServiceResult<(Option<String>, Option<String>)>;

    async fn find_ratings(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        cursor: Option<&str>,
        limit: i32,
    ) -> AppstoreServiceResult<Vec<crate::domain::models::ListingRating>>;

    async fn upsert_rating(
        &self,
        context: &AppstoreRequestContext,
        rating: &crate::domain::models::ListingRating,
    ) -> AppstoreServiceResult<()>;

    async fn recompute_listing_rating_stats(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
    ) -> AppstoreServiceResult<()>;

    /// Effective tenant policy (`false` / version 1 when no row exists).
    async fn find_listing_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
    ) -> AppstoreServiceResult<ListingVisibilityPolicy>;

    /// Compare-and-set the tenant policy: success increments the version by one.
    async fn update_listing_visibility_policy(
        &self,
        context: &AppstoreRequestContext,
        expected_version: i64,
        role_restriction_enabled: bool,
    ) -> AppstoreServiceResult<ListingVisibilityPolicy>;

    /// Replace all grants of one listing and set `role_restricted` in one
    /// transaction, guarded by the listing's optimistic version.
    async fn replace_listing_role_grants(
        &self,
        context: &AppstoreRequestContext,
        listing_id: &ListingId,
        expected_version: i32,
        role_codes: &[String],
    ) -> AppstoreServiceResult<i32>;

    /// Grant codes per listing id in one tenant (empty list = open to all roles).
    async fn find_listing_role_grants(
        &self,
        context: &AppstoreRequestContext,
        listing_ids: &[String],
    ) -> AppstoreServiceResult<HashMap<String, Vec<String>>>;

    /// Consumer-side role gate for one listing: policy off, open record, or
    /// intersection between the server-resolved viewer roles and the grants.
    async fn listing_role_visibility_allows(
        &self,
        context: &AppstoreRequestContext,
        listing: &Listing,
    ) -> AppstoreServiceResult<bool>;
}
