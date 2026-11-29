use crate::mapper;
use sdkwork_appstore_release_service::context::AppstoreRequestContext;
use sdkwork_appstore_release_service::domain::results::{
    AdminDownloadGrantResult, ListReleaseArtifactsResult, ListReleasesResult, RetrieveReleaseResult,
};
use sdkwork_appstore_release_service::error::AppstoreServiceError;
use sdkwork_appstore_release_service::ReleaseOperations;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteHandlerPlan {
    pub operation_id: &'static str,
    pub handler_name: &'static str,
    pub service_method: &'static str,
}

pub const ROUTE_HANDLER_PLANS: &[RouteHandlerPlan] = &[
    RouteHandlerPlan {
        operation_id: "appstore.releases.list",
        handler_name: "releases_admin_list",
        service_method: "list_releases",
    },
    RouteHandlerPlan {
        operation_id: "appstore.releases.retrieve",
        handler_name: "releases_admin_retrieve",
        service_method: "retrieve_release_for_admin",
    },
    RouteHandlerPlan {
        operation_id: "appstore.releases.artifacts.list",
        handler_name: "releases_admin_artifacts_list",
        service_method: "list_release_artifacts",
    },
    RouteHandlerPlan {
        operation_id: "appstore.downloadGrants.create",
        handler_name: "admin_download_grants_create",
        service_method: "create_admin_download_grant",
    },
];

pub fn route_handler_plans() -> &'static [RouteHandlerPlan] {
    ROUTE_HANDLER_PLANS
}

pub async fn releases_admin_list<S: ReleaseOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    q: Option<String>,
    release_status: Option<String>,
    platform: Option<String>,
    channel_id: Option<String>,
    listing_id: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> Result<ListReleasesResult, AppstoreServiceError> {
    let cmd = mapper::request::map_list_releases(
        q,
        release_status,
        platform,
        channel_id,
        listing_id,
        cursor,
        page_size,
    );
    service.list_releases(context, cmd).await
}

pub async fn releases_admin_retrieve<S: ReleaseOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    release_id: String,
) -> Result<RetrieveReleaseResult, AppstoreServiceError> {
    let cmd = mapper::request::map_retrieve_release(release_id);
    service.retrieve_release_for_admin(context, cmd).await
}

pub async fn releases_admin_artifacts_list<S: ReleaseOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    release_id: String,
    cursor: Option<String>,
    page_size: Option<i32>,
) -> Result<ListReleaseArtifactsResult, AppstoreServiceError> {
    let cmd = mapper::request::map_list_release_artifacts(release_id, cursor, page_size);
    service.list_release_artifacts(context, cmd).await
}

pub async fn admin_download_grants_create<S: ReleaseOperations>(
    service: &S,
    context: &AppstoreRequestContext,
    artifact_id: String,
) -> Result<AdminDownloadGrantResult, AppstoreServiceError> {
    let cmd = mapper::request::map_create_admin_download_grant(artifact_id);
    service.create_admin_download_grant(context, cmd).await
}
