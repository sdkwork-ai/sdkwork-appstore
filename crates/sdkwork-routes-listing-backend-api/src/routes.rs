//! Route registration descriptors for sdkwork-routes-listing-backend-api.

pub use sdkwork_appstore_routes_common::RouteDefinition;
use sdkwork_web_core::RouteAuth;

pub const ROUTES: &[RouteDefinition] = &[
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/listings",
        operation_id: "appstore.listings.admin.list",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_list",
        service_method: "listings_admin_list",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/listings/summary",
        operation_id: "appstore.listings.admin.summary.retrieve",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_summary_retrieve",
        service_method: "listings_admin_summary_retrieve",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/listings/{listingId}",
        operation_id: "appstore.listings.admin.retrieve",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_retrieve",
        service_method: "listings_admin_retrieve",
    },
    RouteDefinition {
        method: "PATCH",
        path: "/backend/v3/api/listings/{listingId}/visibility",
        operation_id: "appstore.listings.admin.visibility.update",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_visibility_update",
        service_method: "listings_admin_visibility_update",
    },
    RouteDefinition {
        method: "PATCH",
        path: "/backend/v3/api/listings/{listingId}/status",
        operation_id: "appstore.listings.admin.status.update",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_status_update",
        service_method: "listings_admin_status_update",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/applications/{appId}/download_profile",
        operation_id: "appstore.applications.downloadProfile.retrieve",
        auth: RouteAuth::DualToken,
        handler: "applications_download_profile_retrieve",
        service_method: "applications_download_profile_retrieve",
    },
    RouteDefinition {
        method: "PUT",
        path: "/backend/v3/api/applications/{appId}/download_profile",
        operation_id: "appstore.applications.downloadProfile.update",
        auth: RouteAuth::DualToken,
        handler: "applications_download_profile_update",
        service_method: "applications_download_profile_update",
    },
    RouteDefinition {
        method: "PUT",
        path: "/backend/v3/api/listings/{listingId}/role_grants",
        operation_id: "appstore.listings.admin.roleGrants.update",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_role_grants_update",
        service_method: "update_listing_role_grants",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/listings/public",
        operation_id: "appstore.listings.admin.public.list",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_public_list",
        service_method: "admin_public_list_listings",
    },
    RouteDefinition {
        method: "POST",
        path: "/backend/v3/api/listings/public/{listingId}/import",
        operation_id: "appstore.listings.admin.public.import",
        auth: RouteAuth::DualToken,
        handler: "listings_admin_public_import",
        service_method: "admin_import_public_listing",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/appstore/catalog/visibility_policy",
        operation_id: "appstore.catalog.visibilityPolicy.retrieve",
        auth: RouteAuth::DualToken,
        handler: "catalog_visibility_policy_retrieve",
        service_method: "retrieve_visibility_policy",
    },
    RouteDefinition {
        method: "PUT",
        path: "/backend/v3/api/appstore/catalog/visibility_policy",
        operation_id: "appstore.catalog.visibilityPolicy.update",
        auth: RouteAuth::DualToken,
        handler: "catalog_visibility_policy_update",
        service_method: "update_visibility_policy",
    },
];

pub fn route_definitions() -> &'static [RouteDefinition] {
    ROUTES
}
