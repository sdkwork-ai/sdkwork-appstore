use sdkwork_appstore_listing_service::domain::models::{
    AdminListingCategory, AdminListingRecord, Listing,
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
