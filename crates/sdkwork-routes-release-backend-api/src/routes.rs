//! Route registration descriptors for sdkwork-routes-release-backend-api.

pub use sdkwork_appstore_routes_common::RouteDefinition;
use sdkwork_web_core::RouteAuth;

pub const ROUTES: &[RouteDefinition] = &[
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/releases",
        operation_id: "appstore.releases.list",
        auth: RouteAuth::DualToken,
        handler: "releases_admin_list",
        service_method: "list_releases",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/releases/{releaseId}",
        operation_id: "appstore.releases.retrieve",
        auth: RouteAuth::DualToken,
        handler: "releases_admin_retrieve",
        service_method: "retrieve_release_for_admin",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/releases/{releaseId}/artifacts",
        operation_id: "appstore.releases.artifacts.list",
        auth: RouteAuth::DualToken,
        handler: "releases_admin_artifacts_list",
        service_method: "list_release_artifacts",
    },
    RouteDefinition {
        method: "POST",
        path: "/backend/v3/api/releases/{releaseId}/retire",
        operation_id: "appstore.releases.admin.retire",
        auth: RouteAuth::DualToken,
        handler: "releases_admin_retire",
        service_method: "admin_retire_release",
    },
    RouteDefinition {
        method: "PUT",
        path: "/backend/v3/api/releases/{releaseId}/rollout",
        operation_id: "appstore.releases.admin.rollout.update",
        auth: RouteAuth::DualToken,
        handler: "releases_admin_rollout_update",
        service_method: "admin_update_rollout",
    },
    RouteDefinition {
        method: "POST",
        path: "/backend/v3/api/download_grants",
        operation_id: "appstore.downloadGrants.create",
        auth: RouteAuth::DualToken,
        handler: "admin_download_grants_create",
        service_method: "create_admin_download_grant",
    },
    RouteDefinition {
        method: "GET",
        path: "/backend/v3/api/download_grants",
        operation_id: "appstore.downloadGrants.admin.list",
        auth: RouteAuth::DualToken,
        handler: "admin_download_grants_list",
        service_method: "list_download_grants",
    },
    RouteDefinition {
        method: "POST",
        path: "/backend/v3/api/download_grants/{grantId}/revoke",
        operation_id: "appstore.downloadGrants.admin.revoke",
        auth: RouteAuth::DualToken,
        handler: "admin_download_grants_revoke",
        service_method: "revoke_download_grant",
    },
];

pub fn route_definitions() -> &'static [RouteDefinition] {
    ROUTES
}
