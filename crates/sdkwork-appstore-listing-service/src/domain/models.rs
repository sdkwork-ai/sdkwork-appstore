//! Listing domain models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ListingId(pub String);

impl ListingId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListingStatus {
    Draft,
    Active,
    Delisted,
    Suspended,
    Deleted,
}

impl ListingStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Delisted => "delisted",
            Self::Suspended => "suspended",
            Self::Deleted => "deleted",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "draft" => Some(Self::Draft),
            "active" | "published" => Some(Self::Active),
            "delisted" => Some(Self::Delisted),
            "suspended" => Some(Self::Suspended),
            "deleted" => Some(Self::Deleted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StorefrontVisibility {
    Visible,
    Hidden,
    Featured,
}

impl StorefrontVisibility {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Hidden => "hidden",
            Self::Featured => "featured",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "visible" => Some(Self::Visible),
            "hidden" => Some(Self::Hidden),
            "featured" => Some(Self::Featured),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewStatus {
    NotSubmitted,
    Pending,
    InReview,
    Approved,
    Rejected,
}

impl ReviewStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NotSubmitted => "not_submitted",
            Self::Pending => "pending",
            Self::InReview => "in_review",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "not_submitted" => Some(Self::NotSubmitted),
            "pending" => Some(Self::Pending),
            "in_review" => Some(Self::InReview),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PricingModel {
    Free,
    Paid,
    Freemium,
    Subscription,
}

impl PricingModel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Paid => "paid",
            Self::Freemium => "freemium",
            Self::Subscription => "subscription",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "free" | "FREE" => Some(Self::Free),
            "paid" | "PAID" => Some(Self::Paid),
            "freemium" | "FREEMIUM" => Some(Self::Freemium),
            "subscription" | "SUBSCRIPTION" => Some(Self::Subscription),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListingType {
    App,
    Game,
    Plugin,
    Extension,
}

impl ListingType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Game => "game",
            Self::Plugin => "plugin",
            Self::Extension => "extension",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "app" | "APP" => Some(Self::App),
            "game" | "GAME" => Some(Self::Game),
            "plugin" | "PLUGIN" => Some(Self::Plugin),
            "extension" | "EXTENSION" => Some(Self::Extension),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubmissionType {
    Initial,
    Metadata,
    Release,
}

impl SubmissionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Metadata => "metadata",
            Self::Release => "release",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "initial" | "INITIAL" => Some(Self::Initial),
            "metadata" | "METADATA" => Some(Self::Metadata),
            "release" | "RELEASE" => Some(Self::Release),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubmissionStatus {
    Submitted,
    UnderReview,
    Approved,
    Rejected,
    Withdrawn,
}

impl SubmissionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::UnderReview => "under_review",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Withdrawn => "withdrawn",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "submitted" => Some(Self::Submitted),
            "under_review" => Some(Self::UnderReview),
            "approved" => Some(Self::Approved),
            "rejected" => Some(Self::Rejected),
            "withdrawn" => Some(Self::Withdrawn),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MediaRole {
    Icon,
    Screenshot,
    PreviewVideo,
    FeatureGraphic,
}

impl MediaRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Icon => "icon",
            Self::Screenshot => "screenshot",
            Self::PreviewVideo => "preview_video",
            Self::FeatureGraphic => "feature_graphic",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "icon" | "ICON" => Some(Self::Icon),
            "screenshot" | "SCREENSHOT" => Some(Self::Screenshot),
            "preview_video" | "PREVIEW_VIDEO" => Some(Self::PreviewVideo),
            "feature_graphic" | "FEATURE_GRAPHIC" => Some(Self::FeatureGraphic),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub id: ListingId,
    pub tenant_id: String,
    pub organization_id: String,
    pub publisher_id: String,
    pub listing_no: String,
    pub app_id: String,
    pub app_key: String,
    pub listing_slug: String,
    pub listing_type: ListingType,
    pub pricing_model: PricingModel,
    pub listing_status: ListingStatus,
    pub storefront_visibility: StorefrontVisibility,
    pub review_status: ReviewStatus,
    pub primary_category_id: Option<String>,
    pub default_locale: String,
    pub age_rating_code: Option<String>,
    pub content_rating_json: serde_json::Value,
    pub official_website_url: Option<String>,
    pub support_url: Option<String>,
    pub privacy_policy_url: Option<String>,
    pub comments_thread_id: Option<String>,
    pub commerce_product_id: Option<String>,
    pub current_release_id: Option<String>,
    pub featured_score: i32,
    pub download_count: i64,
    pub average_rating: Option<String>,
    pub rating_count: i32,
    pub version: i32,
    pub submitted_at: Option<DateTime<Utc>>,
    pub published_at: Option<DateTime<Utc>>,
    pub delisted_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Distribution projection from `appstore_application` (detail reads): raw
    /// platform codes resolving the acquisition mode (web open / installer
    /// / QR). `None` when the read path does not join the app projection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub platforms: Option<Vec<String>>,
    /// Direct-open URL for web/H5 distributions; the QR scan target otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_url: Option<String>,
    /// Whether the listing currently offers a remix download.
    ///
    /// Derived per read from the deployment binding plus deploy's source
    /// readiness (see `sdkwork-appstore-remix-service`); it is never stored, and
    /// an unreadable binding or unreachable deploy resolves to `false`.
    #[serde(default)]
    pub remixable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct StoreApp {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub publisher_id: String,
    pub app_no: String,
    pub app_key: String,
    pub app_slug: String,
    pub display_name: String,
    pub default_locale: String,
    pub app_type: String,
    pub app_status: String,
    pub distribution_status: String,
    pub review_status: String,
    pub current_listing_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Listing {
    pub fn is_active(&self) -> bool {
        self.listing_status == ListingStatus::Active && self.deleted_at.is_none()
    }

    pub fn is_visible(&self) -> bool {
        self.is_active()
            && matches!(
                self.storefront_visibility,
                StorefrontVisibility::Visible | StorefrontVisibility::Featured
            )
    }

    pub fn can_submit(&self) -> bool {
        matches!(
            self.listing_status,
            ListingStatus::Draft | ListingStatus::Active
        ) && self.deleted_at.is_none()
    }

    pub fn can_update(&self) -> bool {
        !matches!(
            self.listing_status,
            ListingStatus::Suspended | ListingStatus::Deleted
        ) && self.deleted_at.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct ListingLocalization {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub listing_id: ListingId,
    pub locale: String,
    pub display_name: String,
    pub subtitle: Option<String>,
    pub short_description: String,
    pub full_description: String,
    pub whats_new_summary: Option<String>,
    pub keywords_json: serde_json::Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct ListingMedia {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub listing_id: ListingId,
    pub media_role: MediaRole,
    pub media_resource_id: String,
    pub drive_node_id: Option<String>,
    pub platform_scope: String,
    pub sort_order: i32,
    pub locale: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct ListingCategoryBinding {
    pub id: String,
    pub tenant_id: String,
    pub listing_id: ListingId,
    pub category_id: String,
    pub is_primary: bool,
    pub created_at: DateTime<Utc>,
}

/// One category an operator inventory row is filed under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListingCategory {
    pub category_id: String,
    pub category_code: String,
    /// Category name in the listing's default locale, falling back to the code.
    pub display_name: String,
    /// Whether this is the listing's primary category.
    pub is_primary: bool,
}

/// Read projection that turns one raw [`Listing`] into an operator inventory row.
///
/// The authority stores the listing identity, its localized display name, its
/// icon media, and its category bindings in separate tables; the inventory list
/// joins them so an operator sees the app, not its identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListingRecord {
    pub listing: Listing,
    pub display_name: String,
    pub icon_media_resource_id: Option<String>,
    pub categories: Vec<AdminListingCategory>,
    /// IAM role codes granted to this listing (`[]` = open to every role).
    #[serde(default)]
    pub allowed_role_codes: Vec<String>,
}

/// Tenant- and organization-scoped operator inventory counters.
///
/// The counters cover every listing matching the same filters as the admin
/// list, not only the rows of one page. Each counter is a 64-bit integer and
/// crosses the JSON boundary as a decimal string (`API_SPEC.md` §13.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListingSummary {
    /// All listings matching the filters.
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub total: i64,
    /// Listings whose `listing_status` is `active`.
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub published: i64,
    /// Listings whose `review_status` is `in_review`.
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub in_review: i64,
    /// Listings whose `storefront_visibility` is `featured`.
    #[serde(with = "sdkwork_utils_rust::serde_int64")]
    pub featured: i64,
}

/// Joined display fields for one listing, keyed by the listing it enriches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListingEnrichment {
    pub listing_id: String,
    pub display_name: String,
    pub icon_media_resource_id: Option<String>,
    pub categories: Vec<AdminListingCategory>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct ListingSubmission {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub listing_id: ListingId,
    pub release_id: Option<String>,
    pub submission_no: String,
    pub submission_type: SubmissionType,
    pub submission_status: SubmissionStatus,
    pub submitted_by: String,
    pub submitted_at: DateTime<Utc>,
    pub payload_snapshot_json: serde_json::Value,
    pub idempotency_key: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_listing_summary_serializes_int64_counts_as_decimal_strings() {
        let summary = AdminListingSummary {
            total: 9_007_199_254_740_993,
            published: 2,
            in_review: 3,
            featured: 4,
        };

        let value = serde_json::to_value(&summary).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "total": "9007199254740993",
                "published": "2",
                "inReview": "3",
                "featured": "4"
            })
        );
        let object = value.as_object().unwrap();
        assert_eq!(
            object.len(),
            4,
            "the summary data object has exactly four fields"
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct RegionalAvailability {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub listing_id: ListingId,
    pub region_code: String,
    pub availability_status: String,
    pub effective_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct ListingRating {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub listing_id: ListingId,
    pub user_id: String,
    pub rating: i32,
    pub title: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Operator-owned scan/delivery targets of one application.
///
/// The storefront download detail page (`/app/{appId}`) presents the
/// application delivery surfaces. The PC and H5 entries resolve from the
/// per-platform release matrix; the two code targets are operator input and
/// live here, one aggregate per application. `app_id` is the only coupling to
/// the catalog, so publishing and releases never depend on this row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
pub struct AppDownloadProfile {
    pub id: String,
    pub tenant_id: String,
    pub organization_id: String,
    pub app_id: String,
    /// Scan target of the mobile-app code; empty when no code is published.
    pub mobile_app_qr_url: Option<String>,
    /// Scan target of the mini-program code; empty when no code is published.
    pub miniprogram_qr_url: Option<String>,
    /// Mini-program platform token (`wechat`, `alipay`, `douyin`, `qq`) when named.
    pub miniprogram_platform_code: Option<String>,
    /// Operator subject of the last write.
    pub updated_by: Option<String>,
    pub version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
