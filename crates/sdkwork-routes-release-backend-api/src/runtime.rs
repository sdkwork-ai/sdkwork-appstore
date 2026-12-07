use crate::handlers::{
    admin_download_grants_create, admin_download_grants_list, admin_download_grants_revoke,
    releases_admin_artifacts_list, releases_admin_list, releases_admin_retire,
    releases_admin_retrieve, releases_admin_rollout_update,
};
use crate::mapper::response::{
    map_admin_download_grant, map_download_grant_summary, map_release, map_release_artifact,
    map_release_with_rollout, map_rollout,
};
use axum::extract::{Extension, Json, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::Router;
use sdkwork_web_core::WebRequestContext;

use sdkwork_appstore_routes_common::http_support::{
    created, map_release_error, ok_item, ok_page, to_release_context,
};
use sdkwork_appstore_routes_common::AppState;

#[derive(Debug, serde::Deserialize)]
struct ReleasesQuery {
    q: Option<String>,
    status: Option<String>,
    platform: Option<String>,
    channel_id: Option<String>,
    listing_id: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
}

#[derive(Debug, serde::Deserialize)]
struct ReleaseArtifactsQuery {
    cursor: Option<String>,
    page_size: Option<i32>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminDownloadGrantCreateBody {
    artifact_id: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AdminReleaseRetireBody {
    #[serde(default)]
    reason_code: Option<String>,
    #[serde(default)]
    reason_detail: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AdminRolloutUpdateBody {
    rollout_strategy: String,
    target_percentage: i32,
    #[serde(default)]
    region_filter: Option<Vec<String>>,
    #[serde(default)]
    device_filter: Option<serde_json::Value>,
    #[serde(default)]
    reason_code: Option<String>,
    #[serde(default)]
    reason_detail: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct AdminDownloadGrantsQuery {
    status: Option<String>,
    listing_id: Option<String>,
    release_id: Option<String>,
    artifact_id: Option<String>,
    user_id: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AdminDownloadGrantRevokeBody {
    #[serde(default)]
    reason_code: Option<String>,
    #[serde(default)]
    reason_detail: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/backend/v3/api/releases", get(releases_admin_list_handler))
        .route(
            "/backend/v3/api/releases/{releaseId}",
            get(releases_admin_retrieve_handler),
        )
        .route(
            "/backend/v3/api/releases/{releaseId}/artifacts",
            get(releases_admin_artifacts_list_handler),
        )
        .route(
            "/backend/v3/api/releases/{releaseId}/retire",
            post(releases_admin_retire_handler),
        )
        .route(
            "/backend/v3/api/releases/{releaseId}/rollout",
            put(releases_admin_rollout_update_handler),
        )
        .route(
            "/backend/v3/api/download_grants",
            get(admin_download_grants_list_handler).post(admin_download_grants_create_handler),
        )
        .route(
            "/backend/v3/api/download_grants/{grantId}/revoke",
            post(admin_download_grants_revoke_handler),
        )
}

async fn releases_admin_list_handler(
    State(state): State<AppState>,
    context: Option<Extension<WebRequestContext>>,
    Query(query): Query<ReleasesQuery>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match releases_admin_list(
        &state.release_service,
        &ctx,
        query.q,
        query.status,
        query.platform,
        query.channel_id,
        query.listing_id,
        query.cursor,
        query.page_size,
    )
    .await
    {
        Ok(result) => {
            let items: Vec<_> = result.releases.into_iter().map(map_release).collect();
            ok_page(context.as_ref(), items, result.next_cursor, result.has_more)
        }
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn releases_admin_retrieve_handler(
    State(state): State<AppState>,
    Path(release_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match releases_admin_retrieve(&state.release_service, &ctx, release_id).await {
        Ok(result) => match result.release {
            Some(release) => ok_item(
                context.as_ref(),
                map_release_with_rollout(release, result.rollout),
            ),
            None => map_release_error(
                context.as_ref(),
                sdkwork_appstore_release_service::error::AppstoreServiceError::NotFound(
                    "Release not found".to_string(),
                ),
            ),
        },
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn releases_admin_artifacts_list_handler(
    State(state): State<AppState>,
    Path(release_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Query(query): Query<ReleaseArtifactsQuery>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match releases_admin_artifacts_list(
        &state.release_service,
        &ctx,
        release_id,
        query.cursor,
        query.page_size,
    )
    .await
    {
        Ok(result) => {
            let items: Vec<_> = result
                .artifacts
                .into_iter()
                .map(map_release_artifact)
                .collect();
            ok_page(context.as_ref(), items, result.next_cursor, result.has_more)
        }
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn admin_download_grants_create_handler(
    State(state): State<AppState>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AdminDownloadGrantCreateBody>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match admin_download_grants_create(&state.release_service, &ctx, body.artifact_id).await {
        Ok(result) => created(context.as_ref(), map_admin_download_grant(result)),
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn releases_admin_retire_handler(
    State(state): State<AppState>,
    Path(release_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AdminReleaseRetireBody>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match releases_admin_retire(
        &state.release_service,
        &ctx,
        release_id,
        body.reason_code,
        body.reason_detail,
    )
    .await
    {
        Ok(result) => ok_item(context.as_ref(), map_release(result.release)),
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn releases_admin_rollout_update_handler(
    State(state): State<AppState>,
    Path(release_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AdminRolloutUpdateBody>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match releases_admin_rollout_update(
        &state.release_service,
        &ctx,
        release_id,
        body.rollout_strategy,
        body.target_percentage,
        body.region_filter,
        body.device_filter,
        body.reason_code,
        body.reason_detail,
    )
    .await
    {
        Ok(result) => ok_item(context.as_ref(), map_rollout(result.rollout)),
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn admin_download_grants_list_handler(
    State(state): State<AppState>,
    context: Option<Extension<WebRequestContext>>,
    Query(query): Query<AdminDownloadGrantsQuery>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match admin_download_grants_list(
        &state.release_service,
        &ctx,
        query.status,
        query.listing_id,
        query.release_id,
        query.artifact_id,
        query.user_id,
        query.cursor,
        query.page_size,
    )
    .await
    {
        Ok(result) => {
            let items: Vec<_> = result
                .grants
                .into_iter()
                .map(map_download_grant_summary)
                .collect();
            ok_page(context.as_ref(), items, result.next_cursor, result.has_more)
        }
        Err(error) => map_release_error(context.as_ref(), error),
    }
}

async fn admin_download_grants_revoke_handler(
    State(state): State<AppState>,
    Path(grant_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AdminDownloadGrantRevokeBody>,
) -> Response {
    let ctx = match to_release_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match admin_download_grants_revoke(
        &state.release_service,
        &ctx,
        grant_id,
        body.reason_code,
        body.reason_detail,
    )
    .await
    {
        Ok(result) => ok_item(context.as_ref(), map_download_grant_summary(result.grant)),
        Err(error) => map_release_error(context.as_ref(), error),
    }
}
