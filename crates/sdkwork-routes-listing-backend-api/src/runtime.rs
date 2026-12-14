use crate::handlers::{
    applications_download_profile_retrieve, applications_download_profile_update,
    listings_admin_list, listings_admin_retrieve, listings_admin_status_update,
    listings_admin_visibility_update,
};
use crate::mapper::response::{
    map_admin_listing_items, AdminListingResponse, AppDownloadProfileResponse,
};
use axum::extract::{Extension, Json, Path, Query, State};
use axum::response::Response;
use axum::routing::{get, patch};
use axum::Router;
use sdkwork_web_core::WebRequestContext;

use sdkwork_appstore_routes_common::http_support::{
    map_listing_error, ok_item, ok_page, to_listing_context,
};
use sdkwork_appstore_routes_common::AppState;

#[derive(Debug, serde::Deserialize)]
struct AdminListingsQuery {
    status_filter: Option<String>,
    review_status_filter: Option<String>,
    publisher_id: Option<String>,
    q: Option<String>,
    cursor: Option<String>,
    page_size: Option<i32>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct AdminVisibilityUpdateBody {
    storefront_visibility: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AdminStatusUpdateBody {
    listing_status: String,
    #[serde(default)]
    reason_code: Option<String>,
    #[serde(default)]
    reason_detail: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AppDownloadProfileUpdateBody {
    #[serde(default)]
    mobile_app_qr_url: Option<String>,
    #[serde(default)]
    miniprogram_qr_url: Option<String>,
    #[serde(default)]
    miniprogram_platform_code: Option<String>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/backend/v3/api/listings", get(admin_listings_list))
        .route(
            "/backend/v3/api/listings/{listingId}",
            get(admin_listing_retrieve),
        )
        .route(
            "/backend/v3/api/listings/{listingId}/visibility",
            patch(admin_listing_visibility_update),
        )
        .route(
            "/backend/v3/api/listings/{listingId}/status",
            patch(admin_listing_status_update),
        )
        .route(
            "/backend/v3/api/applications/{appId}/download_profile",
            get(application_download_profile_retrieve).put(application_download_profile_update),
        )
}

async fn admin_listings_list(
    State(state): State<AppState>,
    context: Option<Extension<WebRequestContext>>,
    Query(query): Query<AdminListingsQuery>,
) -> Response {
    let ctx = match to_listing_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match listings_admin_list(
        &state.listing_service,
        &ctx,
        query.status_filter,
        query.review_status_filter,
        query.publisher_id,
        query.q,
        query.cursor,
        query.page_size,
    )
    .await
    {
        Ok(result) => {
            let items = map_admin_listing_items(result.listings);
            ok_page(context.as_ref(), items, result.next_cursor, result.has_more)
        }
        Err(error) => map_listing_error(context.as_ref(), error),
    }
}

async fn admin_listing_retrieve(
    State(state): State<AppState>,
    Path(listing_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
) -> Response {
    let ctx = match to_listing_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match listings_admin_retrieve(&state.listing_service, &ctx, listing_id).await {
        Ok(result) => ok_item(
            context.as_ref(),
            result.listing.map(AdminListingResponse::from),
        ),
        Err(error) => map_listing_error(context.as_ref(), error),
    }
}

async fn admin_listing_visibility_update(
    State(state): State<AppState>,
    Path(listing_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AdminVisibilityUpdateBody>,
) -> Response {
    let ctx = match to_listing_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match listings_admin_visibility_update(
        &state.listing_service,
        &ctx,
        listing_id,
        body.storefront_visibility,
    )
    .await
    {
        Ok(result) => ok_item(context.as_ref(), result.listing),
        Err(error) => map_listing_error(context.as_ref(), error),
    }
}

async fn admin_listing_status_update(
    State(state): State<AppState>,
    Path(listing_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AdminStatusUpdateBody>,
) -> Response {
    let ctx = match to_listing_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match listings_admin_status_update(
        &state.listing_service,
        &ctx,
        listing_id,
        body.listing_status,
        body.reason_code,
        body.reason_detail,
    )
    .await
    {
        Ok(result) => ok_item(context.as_ref(), result.listing),
        Err(error) => map_listing_error(context.as_ref(), error),
    }
}

async fn application_download_profile_retrieve(
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
) -> Response {
    let ctx = match to_listing_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match applications_download_profile_retrieve(&state.listing_service, &ctx, app_id.clone()).await
    {
        Ok(result) => ok_item(
            context.as_ref(),
            Some(
                result
                    .profile
                    .map(AppDownloadProfileResponse::from)
                    .unwrap_or_else(|| AppDownloadProfileResponse::empty(app_id)),
            ),
        ),
        Err(error) => map_listing_error(context.as_ref(), error),
    }
}

async fn application_download_profile_update(
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    context: Option<Extension<WebRequestContext>>,
    Json(body): Json<AppDownloadProfileUpdateBody>,
) -> Response {
    let ctx = match to_listing_context(context.as_ref()) {
        Ok(ctx) => ctx,
        Err(resp) => return resp,
    };
    match applications_download_profile_update(
        &state.listing_service,
        &ctx,
        app_id,
        body.mobile_app_qr_url,
        body.miniprogram_qr_url,
        body.miniprogram_platform_code,
    )
    .await
    {
        Ok(result) => ok_item(
            context.as_ref(),
            Some(AppDownloadProfileResponse::from(result.profile)),
        ),
        Err(error) => map_listing_error(context.as_ref(), error),
    }
}
