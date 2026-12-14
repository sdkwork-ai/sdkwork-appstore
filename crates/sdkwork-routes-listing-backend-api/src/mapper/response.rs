use sdkwork_appstore_listing_service::domain::models::{
    AdminListingCategory, AdminListingRecord, AppDownloadProfile, Listing,
};
use sdkwork_appstore_listing_service::domain::results::{
    AdminListListingsResult, AdminRetrieveListingResult, AdminUpdateListingVisibilityResult,
};
use serde::Serialize;

/// One category of an operator inventory row.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListingCategoryResponse {
    pub category_id: String,
    pub category_code: String,
    pub display_name: String,
    pub is_primary: bool,
}

/// Operator inventory row: the listing plus its display projection.
///
/// The listing fields stay flattened at the top level so an existing consumer
/// that reads `id`/`listingStatus` keeps working, while the operator UI gains
/// the localized name, icon media reference, and category list.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListingResponse {
    #[serde(flatten)]
    pub listing: Listing,
    pub display_name: String,
    pub icon_media_resource_id: Option<String>,
    pub categories: Vec<AdminListingCategoryResponse>,
    /// IAM role codes granted to this listing (`[]` = open to every role).
    pub allowed_role_codes: Vec<String>,
}

impl From<AdminListingRecord> for AdminListingResponse {
    fn from(record: AdminListingRecord) -> Self {
        Self {
            listing: record.listing,
            display_name: record.display_name,
            icon_media_resource_id: record.icon_media_resource_id,
            categories: record
                .categories
                .into_iter()
                .map(AdminListingCategoryResponse::from)
                .collect(),
            allowed_role_codes: record.allowed_role_codes,
        }
    }
}

impl From<AdminListingCategory> for AdminListingCategoryResponse {
    fn from(category: AdminListingCategory) -> Self {
        Self {
            category_id: category.category_id,
            category_code: category.category_code,
            display_name: category.display_name,
            is_primary: category.is_primary,
        }
    }
}

pub fn map_admin_list_listings_response(
    result: AdminListListingsResult,
) -> AdminListListingsResult {
    result
}

/// Flatten one operator inventory page into its wire rows.
pub fn map_admin_listing_items(records: Vec<AdminListingRecord>) -> Vec<AdminListingResponse> {
    records
        .into_iter()
        .map(AdminListingResponse::from)
        .collect()
}

pub fn map_admin_retrieve_listing_response(
    result: AdminRetrieveListingResult,
) -> AdminRetrieveListingResult {
    result
}

pub fn map_admin_update_listing_visibility_response(
    result: AdminUpdateListingVisibilityResult,
) -> AdminUpdateListingVisibilityResult {
    result
}

/// Operator download profile of one application.
///
/// A missing profile is reported as an empty profile (`version = 0`, no
/// timestamps) rather than `null`, so the operator console always receives the
/// same shape and a `null` never has to be interpreted as "cleared by someone".
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDownloadProfileResponse {
    pub app_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mobile_app_qr_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miniprogram_qr_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub miniprogram_platform_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<String>,
    pub version: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

impl AppDownloadProfileResponse {
    /// Empty profile of an application that has none stored.
    pub fn empty(app_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            mobile_app_qr_url: None,
            miniprogram_qr_url: None,
            miniprogram_platform_code: None,
            updated_by: None,
            version: 0,
            updated_at: None,
        }
    }
}

impl From<AppDownloadProfile> for AppDownloadProfileResponse {
    fn from(profile: AppDownloadProfile) -> Self {
        Self {
            app_id: profile.app_id,
            mobile_app_qr_url: profile.mobile_app_qr_url,
            miniprogram_qr_url: profile.miniprogram_qr_url,
            miniprogram_platform_code: profile.miniprogram_platform_code,
            updated_by: profile.updated_by,
            version: profile.version,
            updated_at: Some(profile.updated_at.to_rfc3339()),
        }
    }
}
