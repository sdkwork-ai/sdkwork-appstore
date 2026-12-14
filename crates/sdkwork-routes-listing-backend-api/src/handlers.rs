use crate::mapper;
use sdkwork_appstore_listing_service::context::AppstoreRequestContext;
use sdkwork_appstore_listing_service::domain::results::{
    AdminListListingsResult, AdminRetrieveAppDownloadProfileResult, AdminRetrieveListingResult,
    AdminUpdateAppDownloadProfileResult, AdminUpdateListingStatusResult,
    AdminUpdateListingVisibilityResult,
};
use sdkwork_appstore_listing_service::error::AppstoreServiceError;
use sdkwork_appstore_listing_service::ListingOperations;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteHandlerPlan {
    pub operation_id: &'static str,
    pub handler_name: &'static str,
    pub service_method: &'static str,
}

pub const ROUTE_HANDLER_PLANS: &[RouteHandlerPlan] = &[
    RouteHandlerPlan {
        operation_id: "appstore.listings.admin.list",
        handler_name: "listings_admin_list",
        service_method: "admin_list_listings",
    },
    RouteHandlerPlan {
        operation_id: "appstore.listings.admin.retrieve",
        handler_name: "listings_admin_retrieve",
        service_method: "admin_retrieve_listing",
    },
    RouteHandlerPlan {
        operation_id: "appstore.listings.admin.visibility.update",
        handler_name: "listings_admin_visibility_update",
        service_method: "admin_update_listing_visibility",
    },
    RouteHandlerPlan {
        operation_id: "appstore.listings.admin.status.update",
        handler_name: "listings_admin_status_update",
        service_method: "admin_update_status",
    },
    RouteHandlerPlan {
        operation_id: "appstore.applications.downloadProfile.retrieve",
        handler_name: "applications_download_profile_retrieve",
        service_method: "admin_retrieve_app_download_profile",
    },
    RouteHandlerPlan {
        operation_id: "appstore.applications.downloadProfile.update",
        handler_name: "applications_download_profile_update",
        service_method: "admin_update_app_download_profile",
    },
];

pub fn route_handler_plans() -> &'static [RouteHandlerPlan] {
    ROUTE_HANDLER_PLANS
}

pub async fn listings_admin_list<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    status_filter: Option<String>,
    review_status_filter: Option<String>,
    publisher_id: Option<String>,
    q: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> Result<AdminListListingsResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_list_listings(
        status_filter,
        review_status_filter,
        publisher_id,
        q,
        cursor,
        page_size,
    );
    service.admin_list_listings(context, cmd).await
}

pub async fn listings_admin_retrieve<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    listing_id: String,
) -> Result<AdminRetrieveListingResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_retrieve_listing(listing_id);
    service.admin_retrieve_listing(context, cmd).await
}

pub async fn listings_admin_visibility_update<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    listing_id: String,
    storefront_visibility: String,
) -> Result<AdminUpdateListingVisibilityResult, AppstoreServiceError> {
    let cmd =
        mapper::request::map_admin_update_listing_visibility(listing_id, storefront_visibility);
    service.admin_update_visibility(context, cmd).await
}

pub async fn listings_admin_status_update<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    listing_id: String,
    listing_status: String,
    reason_code: Option<String>,
    reason_detail: Option<String>,
) -> Result<AdminUpdateListingStatusResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_update_listing_status(
        listing_id,
        listing_status,
        reason_code,
        reason_detail,
    );
    service.admin_update_status(context, cmd).await
}

pub async fn applications_download_profile_retrieve<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    app_id: String,
) -> Result<AdminRetrieveAppDownloadProfileResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_retrieve_app_download_profile(app_id);
    service
        .admin_retrieve_app_download_profile(context, cmd)
        .await
}

pub async fn applications_download_profile_update<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    app_id: String,
    mobile_app_qr_url: Option<String>,
    miniprogram_qr_url: Option<String>,
    miniprogram_platform_code: Option<String>,
) -> Result<AdminUpdateAppDownloadProfileResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_update_app_download_profile(
        app_id,
        mobile_app_qr_url,
        miniprogram_qr_url,
        miniprogram_platform_code,
    );
    service
        .admin_update_app_download_profile(context, cmd)
        .await
}
