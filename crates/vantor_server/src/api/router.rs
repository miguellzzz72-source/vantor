use crate::api::middleware::track_metrics;
use crate::api::openapi::openapi_router;
use crate::api::routes::auth::auth_api_middleware;
use crate::api::routes::build_routes;
use crate::api::routes::{
    get_agent_router, get_alert_router, get_auth_router, get_capabilities_router,
    get_dataset_router, get_docs_router, get_drift_router, get_eval_scenario_router,
    get_genai_router, get_health_router, get_message_router, get_observability_router,
    get_profile_router, get_service_map_router, get_tag_router, get_trace_router, get_user_router,
};
use crate::api::state::AppState;
use anyhow::{Context, Result};
use axum::Router;
use axum::http::{
    Method,
    header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE},
};
use axum::middleware;
use std::sync::Arc;
use tower_http::cors::CorsLayer;

const ROUTE_PREFIX: &str = "/vantor";

async fn add_api_version_header(
    request: axum::extract::Request,
    next: middleware::Next,
) -> axum::response::Response {
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "x-vantor-api-version",
        axum::http::HeaderValue::from_static("1.0.0"),
    );
    response
}

type ApiRouter = Router<Arc<AppState>>;

fn merge_group(name: &str, routes: impl IntoIterator<Item = ApiRouter>) -> Result<ApiRouter> {
    build_routes(name, || {
        routes
            .into_iter()
            .fold(Router::new(), |all, route| all.merge(route))
    })
}

async fn protected_routes() -> Result<ApiRouter> {
    merge_group(
        "authenticated",
        [
            get_drift_router(ROUTE_PREFIX).await?,
            get_profile_router(ROUTE_PREFIX).await?,
            get_alert_router(ROUTE_PREFIX).await?,
            get_observability_router(ROUTE_PREFIX).await?,
            get_user_router(ROUTE_PREFIX).await?,
            get_tag_router(ROUTE_PREFIX).await?,
            get_trace_router(ROUTE_PREFIX).await?,
            get_genai_router(ROUTE_PREFIX),
            get_agent_router(ROUTE_PREFIX).await?,
            get_message_router(ROUTE_PREFIX).await?,
            get_dataset_router(ROUTE_PREFIX),
            get_service_map_router(ROUTE_PREFIX),
            get_eval_scenario_router(ROUTE_PREFIX),
        ],
    )
}

async fn public_routes() -> Result<ApiRouter> {
    let openapi = tokio::task::spawn_blocking(openapi_router)
        .await
        .context("Failed to build OpenAPI router")?;
    merge_group(
        "public",
        [
            get_health_router(ROUTE_PREFIX).await?,
            get_auth_router(ROUTE_PREFIX).await?,
            get_capabilities_router(ROUTE_PREFIX),
            get_docs_router(ROUTE_PREFIX),
            openapi,
        ],
    )
}

pub async fn create_router(app_state: Arc<AppState>) -> Result<Router> {
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_credentials(true)
        .allow_headers([AUTHORIZATION, ACCEPT, CONTENT_TYPE]);

    let protected = protected_routes()
        .await?
        .route_layer(middleware::from_fn(track_metrics))
        .route_layer(middleware::from_fn_with_state(
            app_state.clone(),
            auth_api_middleware,
        ));
    let public = public_routes().await?;
    build_routes("HTTP", || {
        protected
            .merge(public)
            .layer(middleware::from_fn(add_api_version_header))
            .layer(cors)
            .with_state(app_state)
    })
}
