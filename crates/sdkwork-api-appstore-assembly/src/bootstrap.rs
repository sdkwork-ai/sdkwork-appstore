//! Gateway bootstrap for sdkwork-appstore.

mod decision_listing_projection;
mod submission_moderation;

use std::sync::Arc;

use axum::Router;
use sdkwork_appstore_catalog_service::service::catalog_service::CatalogService;
use sdkwork_appstore_compliance_service::service::compliance_service::ComplianceService;
use sdkwork_appstore_database_host::bootstrap_appstore_database_from_env;
use sdkwork_appstore_library_service::service::library_service::LibraryService;
use sdkwork_appstore_listing_service::service::listing_service::ListingService;
use sdkwork_appstore_market_service::service::market_service::MarketService;
use sdkwork_appstore_moderation_service::service::moderation_service::ModerationService;
use sdkwork_appstore_publisher_service::service::publisher_service::PublisherService;
use sdkwork_appstore_release_service::service::release_service::ReleaseService;
use sdkwork_appstore_repository_sqlx::repository::catalog_repository::SqlxCatalogRepository;
use sdkwork_appstore_repository_sqlx::repository::compliance_repository::SqlxComplianceRepository;
use sdkwork_appstore_repository_sqlx::repository::library_repository::SqlxLibraryRepository;
use sdkwork_appstore_repository_sqlx::repository::listing_repository::SqlxListingRepository;
use sdkwork_appstore_repository_sqlx::repository::market_repository::SqlxMarketRepository;
use sdkwork_appstore_repository_sqlx::repository::moderation_repository::SqlxModerationRepository;
use sdkwork_appstore_repository_sqlx::repository::publisher_repository::SqlxPublisherRepository;
use sdkwork_appstore_repository_sqlx::repository::release_repository::SqlxReleaseRepository;
use sdkwork_appstore_repository_sqlx::repository::remix_repository::SqlxRemixRepository;
use sdkwork_appstore_repository_sqlx::repository::user_store_repository::{
    SqlxListingCardProvider, SqlxUserStoreRepository,
};
use sdkwork_appstore_repository_sqlx::AppstoreSqlxDb;
use sdkwork_appstore_routes_common::AppState;
use sdkwork_appstore_service_host::integrations::http_market_channel_connector::register_http_market_connectors;
use sdkwork_appstore_service_host::integrations::{
    integration_ports_from_env, DeployRemixAdapter, MarketChannelIntegrationAdapter,
    PlatformIntegrationAdapter,
};
use sdkwork_appstore_user_store_service::service::user_store_service::UserStoreService;
use sdkwork_database_sqlx::DatabasePool;
use sdkwork_web_core::stores::{IdempotencyStore, RateLimitStore};

use self::decision_listing_projection::decision_listing_projection_port;
use self::submission_moderation::submission_moderation_port;
pub use sdkwork_web_bootstrap::ApiAssemblyContribution;
use sdkwork_web_bootstrap::{DatabasePoolReadinessCheck, HttpRouteManifest, WebModule};

/// Indivisible host-neutral API assembly contribution (web-bootstrap contract).
pub type ApiAssembly = ApiAssemblyContribution;

/// Assemble the appstore application router from environment variables.
///
/// This function bootstraps the appstore database from environment variables,
/// creates all repositories and services, and builds the router with all route
/// modules. The selected gateway host applies the process web framework once.
pub async fn assemble_api_router() -> Result<ApiAssembly, String> {
    let database_host = bootstrap_appstore_database_from_env().await?;
    assemble_api_router_with_pool(database_host.pool().clone()).await
}

/// Assemble the appstore router against a caller-provided database pool so the
/// platform cloud gateway can share its process-wide PostgreSQL pool.
pub async fn assemble_api_router_with_pool(pool: DatabasePool) -> Result<ApiAssembly, String> {
    let db = AppstoreSqlxDb::from_database_pool(&pool)
        .map_err(|e| format!("Failed to create appstore db from pool: {e}"))?;

    // MODULE_SPEC.md §4.2: sibling SDKWork modules are reached in-process by
    // default. HTTP is an explicit split-deployment opt-in, validated here at
    // startup rather than on the first business request.
    let ports = integration_ports_from_env(&pool)?;
    tracing::info!(
        integration_mode = ports.mode.label(),
        drive_port = ports.release_provider.is_some(),
        search_federation = ports.search_federation.is_some(),
        search_projection = ports.search_projection.is_some(),
        "appstore sibling-module integration ports resolved"
    );

    // Remix reads deploy's per-application source readiness over HTTP. The
    // adapter is always built; a deployment that leaves APPSTORE_DEPLOY_BASE_URL
    // unset keeps the endpoint answering 503 with that exact variable name
    // instead of failing startup or advertising a download it cannot resolve.
    let deploy_remix = DeployRemixAdapter::from_env();
    tracing::info!(
        deploy_remix_configured = std::env::var("APPSTORE_DEPLOY_BASE_URL")
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false),
        "appstore remix deploy integration resolved"
    );

    let publisher_repo = SqlxPublisherRepository::new(db.clone());
    let listing_repo = SqlxListingRepository::new(db.clone());
    let release_repo = SqlxReleaseRepository::new(db.clone());
    let catalog_repo = SqlxCatalogRepository::new(db.clone());
    let library_repo = SqlxLibraryRepository::new(db.clone());
    let moderation_repo = SqlxModerationRepository::new(db.clone());
    let compliance_repo = SqlxComplianceRepository::new(db.clone());
    let market_repo = SqlxMarketRepository::new(db.clone());
    let user_store_repo = SqlxUserStoreRepository::new(db.clone());
    let remix_repo = SqlxRemixRepository::new(db.clone());

    let listing_service = {
        let mut service = ListingService::new(listing_repo);
        if let Ok(adapter) = PlatformIntegrationAdapter::from_env() {
            service = service.with_platform_provider(Arc::new(adapter));
        }
        if let Some(provider) = ports.listing_media_provider.clone() {
            service = service.with_media_provider(provider);
        }
        if let Some(projection) = ports.search_projection.clone() {
            service = service.with_search_projection(projection);
        }
        service
    };

    let moderation_service = ModerationService::new(moderation_repo.clone())
        .with_listing_projection(decision_listing_projection_port(listing_service.clone()));

    let listing_service = listing_service
        .with_moderation_port(submission_moderation_port(moderation_service.clone()));

    let release_service = match ports.release_provider.clone() {
        Some(provider) => ReleaseService::new(release_repo).with_provider(provider),
        None => ReleaseService::new(release_repo),
    };

    let library_service = match ports.library_provider.clone() {
        Some(provider) => LibraryService::new(library_repo).with_provider(provider),
        None => LibraryService::new(library_repo),
    };

    let catalog_service = {
        let mut service = CatalogService::new(catalog_repo);
        if let Some(federation) = ports.search_federation.clone() {
            service = service.with_search_federation(federation);
        }
        service
    };

    let market_service = {
        let mut service = MarketService::new(market_repo);
        if let Ok(adapter) = MarketChannelIntegrationAdapter::from_env() {
            match register_http_market_connectors(adapter) {
                Ok(Some(adapter)) => {
                    service = service.with_market_provider(Arc::new(adapter));
                }
                _ => {}
            }
        }
        service
    };

    let state = AppState {
        publisher_service: PublisherService::new(publisher_repo),
        listing_service,
        release_service,
        catalog_service,
        library_service,
        moderation_service,
        compliance_service: ComplianceService::new(compliance_repo),
        market_service,
        user_store_service: {
            let listing_cards = Arc::new(SqlxListingCardProvider::new(db.clone()));
            UserStoreService::new(user_store_repo).with_listing_cards(listing_cards)
        },
        remix_service: sdkwork_appstore_remix_service::RemixService::new(remix_repo)
            .with_deploy_port(Arc::new(deploy_remix)),
    };

    let business = Router::new()
        .merge(sdkwork_routes_appstore_catalog_app_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_appstore_catalog_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_listing_app_api::gateway_mount(state.clone()))
        .merge(sdkwork_routes_listing_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_publisher_app_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_publisher_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_release_app_api::gateway_mount(state.clone()))
        .merge(sdkwork_routes_release_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_library_app_api::gateway_mount(state.clone()))
        .merge(sdkwork_routes_moderation_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_compliance_app_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_market_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_metrics_backend_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_appstore_catalog_open_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_listing_open_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_release_open_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_user_store_app_api::gateway_mount(
            state.clone(),
        ))
        .merge(sdkwork_routes_user_store_open_api::gateway_mount(state));

    let routes = [
        sdkwork_routes_appstore_catalog_app_api::app_route_manifest(),
        sdkwork_routes_appstore_catalog_backend_api::backend_route_manifest(),
        sdkwork_routes_listing_app_api::app_route_manifest(),
        sdkwork_routes_listing_backend_api::backend_route_manifest(),
        sdkwork_routes_publisher_app_api::app_route_manifest(),
        sdkwork_routes_publisher_backend_api::backend_route_manifest(),
        sdkwork_routes_release_app_api::app_route_manifest(),
        sdkwork_routes_release_backend_api::backend_route_manifest(),
        sdkwork_routes_library_app_api::app_route_manifest(),
        sdkwork_routes_moderation_backend_api::backend_route_manifest(),
        sdkwork_routes_compliance_app_api::app_route_manifest(),
        sdkwork_routes_market_backend_api::backend_route_manifest(),
        sdkwork_routes_metrics_backend_api::backend_route_manifest(),
        sdkwork_routes_appstore_catalog_open_api::open_route_manifest(),
        sdkwork_routes_listing_open_api::open_route_manifest(),
        sdkwork_routes_release_open_api::open_route_manifest(),
        sdkwork_routes_automation_open_api::open_route_manifest(),
        sdkwork_routes_user_store_app_api::app_route_manifest(),
        sdkwork_routes_user_store_open_api::open_route_manifest(),
    ]
    .into_iter()
    .flat_map(|manifest| manifest.routes().to_vec())
    .collect();

    ApiAssemblyContribution::from_manifest(
        "sdkwork-appstore",
        "SDKWork Appstore API",
        business,
        HttpRouteManifest::from_owned_routes(routes),
        Vec::new(),
        Arc::new(DatabasePoolReadinessCheck::new(pool)),
    )
}

/// Build the complete host-neutral appstore contribution for gateway embedding.
pub async fn assemble_contribution_with_pool(
    pool: DatabasePool,
) -> Result<ApiAssemblyContribution, String> {
    assemble_api_router_with_pool(pool).await
}

/// Canonical Web Module definition for this application
/// (API_ASSEMBLY_SPEC §4.1.1): the complete HTTP surface — every route,
/// manifest, and OpenAPI document of this owner — as one installable module.
pub async fn web_module() -> Result<WebModule, String> {
    Ok(WebModule::from_contribution(assemble_api_router().await?))
}

/// Same as [`web_module`] but composed on a process-shared database pool
/// (platform gateways, API_ASSEMBLY_SPEC §4.1.1).
pub async fn web_module_with_pool(pool: DatabasePool) -> Result<WebModule, String> {
    Ok(WebModule::from_contribution(
        assemble_api_router_with_pool(pool).await?,
    ))
}

/// Assemble the cluster-safe web chain stores from environment variables.
///
/// Fixed-window rate limits and idempotency reservations live in the shared
/// appstore database so every gateway replica enforces the same budgets and
/// replays the same responses. Gateways consume these through this assembly
/// integration point instead of depending on the repository layer directly.
pub async fn assemble_web_stores_from_env(
) -> Result<(Arc<dyn RateLimitStore>, Arc<dyn IdempotencyStore>), String> {
    let database_host = bootstrap_appstore_database_from_env().await?;
    let db = AppstoreSqlxDb::from_database_pool(database_host.pool())
        .map_err(|e| format!("Failed to create appstore web store db: {e}"))?;
    let rate_limit_store: Arc<dyn RateLimitStore> =
        Arc::new(sdkwork_appstore_repository_sqlx::AppstoreDbRateLimitStore::new(db.clone()));
    let idempotency_store: Arc<dyn IdempotencyStore> =
        Arc::new(sdkwork_appstore_repository_sqlx::AppstoreDbIdempotencyStore::new(db));
    Ok((rate_limit_store, idempotency_store))
}
