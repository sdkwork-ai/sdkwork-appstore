use crate::handlers::{
    admin_download_grants_create, releases_admin_artifacts_list, releases_admin_list,
    releases_admin_retrieve,
};
use crate::mapper::response::{map_admin_download_grant, map_release, map_release_artifact};
use axum::extract::{Extension, Json, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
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
            "/backend/v3/api/download_grants",
            post(admin_download_grants_create_handler),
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
            Some(release) => ok_item(context.as_ref(), map_release(release)),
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
