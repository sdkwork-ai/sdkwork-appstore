use crate::mapper;
use sdkwork_appstore_listing_service::context::AppstoreRequestContext;
use sdkwork_appstore_listing_service::domain::results::{
    AdminListListingsResult, AdminRetrieveAppDownloadProfileResult, AdminRetrieveListingResult,
    AdminRetrieveListingsSummaryResult, AdminUpdateAppDownloadProfileResult,
    AdminUpdateListingStatusResult, AdminUpdateListingVisibilityResult,
    ListingVisibilityPolicyResult, UpdateListingRoleGrantsResult,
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
        operation_id: "appstore.listings.admin.summary.retrieve",
        handler_name: "listings_admin_summary_retrieve",
        service_method: "admin_retrieve_listings_summary",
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
        operation_id: "appstore.listings.admin.roleGrants.update",
        handler_name: "listings_admin_role_grants_update",
        service_method: "update_listing_role_grants",
    },
    RouteHandlerPlan {
        operation_id: "appstore.catalog.visibilityPolicy.retrieve",
        handler_name: "catalog_visibility_policy_retrieve",
        service_method: "retrieve_visibility_policy",
    },
    RouteHandlerPlan {
        operation_id: "appstore.catalog.visibilityPolicy.update",
        handler_name: "catalog_visibility_policy_update",
        service_method: "update_visibility_policy",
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
    RouteHandlerPlan {
        operation_id: "appstore.listings.admin.public.list",
        handler_name: "listings_admin_public_list",
        service_method: "admin_public_list_listings",
    },
    RouteHandlerPlan {
        operation_id: "appstore.listings.admin.public.import",
        handler_name: "listings_admin_public_import",
        service_method: "admin_import_public_listing",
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

pub async fn listings_admin_public_list<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    q: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> Result<AdminListListingsResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_list_listings(None, None, None, q, cursor, page_size);
    service.admin_public_list_listings(context, cmd).await
}

pub async fn listings_admin_public_import<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    listing_id: String,
) -> Result<AdminRetrieveListingResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_retrieve_listing(listing_id);
    service.admin_import_public_listing(context, cmd).await
}

pub async fn listings_admin_summary_retrieve<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    status_filter: Option<String>,
    review_status_filter: Option<String>,
    publisher_id: Option<String>,
    q: Option<String>,
) -> Result<AdminRetrieveListingsSummaryResult, AppstoreServiceError> {
    let cmd = mapper::request::map_admin_retrieve_listings_summary(
        status_filter,
        review_status_filter,
        publisher_id,
        q,
    );
    service.admin_retrieve_listings_summary(context, cmd).await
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

/// Replace one listing's complete IAM role grant set.
pub async fn listings_admin_role_grants_update<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    listing_id: String,
    allowed_role_codes: Vec<String>,
    expected_version: i32,
) -> Result<UpdateListingRoleGrantsResult, AppstoreServiceError> {
    let cmd =
        sdkwork_appstore_listing_service::domain::commands::UpdateListingRoleGrantsRequest::new(
            listing_id,
            allowed_role_codes,
            expected_version,
        );
    service.update_listing_role_grants(context, cmd).await
}

/// Read the tenant's listing role-visibility switch.
pub async fn catalog_visibility_policy_retrieve<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
) -> Result<ListingVisibilityPolicyResult, AppstoreServiceError> {
    service.retrieve_visibility_policy(context).await
}

/// Compare-and-set the tenant's listing role-visibility switch.
pub async fn catalog_visibility_policy_update<S: ListingOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    role_restriction_enabled: bool,
    expected_version: i64,
) -> Result<ListingVisibilityPolicyResult, AppstoreServiceError> {
    let cmd = sdkwork_appstore_listing_service::domain::commands::UpdateListingVisibilityPolicyRequest::new(
        role_restriction_enabled,
        expected_version,
    );
    service.update_visibility_policy(context, cmd).await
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
