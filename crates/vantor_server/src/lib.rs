pub mod api;
mod lifecycle;
mod runtime;
use crate::api::setup::VantorSetupComponents;
use crate::api::state::AppState;
use anyhow::Context;
use api::router::create_router;
use axum::Router;
use clap::ValueEnum;
pub use runtime::{run_server, start_http_server_with_state, start_server_with_mode};
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;
use tracing::{error, info, instrument, warn};
use vantor_auth::auth::AuthManager;

#[derive(Clone, Debug, Default, ValueEnum)]
pub enum ServeMode {
    /// Run both HTTP and gRPC servers (default)
    #[default]
    Both,
    /// Run only the HTTP server
    Http,
    /// Run only the gRPC server
    Grpc,
}

/// Create shared application state
///
/// This initializes all components once and returns the shared state
/// that both HTTP and gRPC servers will use
#[instrument(skip_all)]
pub async fn create_app_state() -> Result<Arc<AppState>, anyhow::Error> {
    let vantor_components = VantorSetupComponents::new().await?;

    let app_state = Arc::new(AppState {
        db_pool: vantor_components.db_pool,
        task_manager: vantor_components.task_manager,
        auth_manager: AuthManager::new(
            &vantor_components.server_config.auth_settings.jwt_secret,
            &vantor_components.server_config.auth_settings.refresh_secret,
        ),
        config: vantor_components.server_config,
        server_record_tx: vantor_components.server_record_tx,
        trace_record_tx: vantor_components.trace_record_tx,
        tag_record_tx: vantor_components.tag_record_tx,
        trace_service: vantor_components.trace_service,
        trace_summary_service: vantor_components.trace_summary_service,
        trace_dispatch_service: vantor_components.trace_dispatch_service,
        genai_service: vantor_components.genai_service,
        dataset_manager: vantor_components.dataset_manager,
        eval_scenario_service: vantor_components.eval_scenario_service,
    });

    Ok(app_state)
}

/// Create the HTTP router with provided app state
#[instrument(skip_all)]
pub async fn create_http_router(app_state: Arc<AppState>) -> Result<Router, anyhow::Error> {
    create_router(app_state)
        .await
        .with_context(|| "Failed to create router")
}

#[instrument(skip_all)]
pub async fn start_server() -> Result<(), anyhow::Error> {
    start_server_with_mode(ServeMode::Both).await
}

/// Start server in background with handle for management
#[instrument(skip_all)]
pub fn start_server_in_background() -> Arc<Mutex<Option<JoinHandle<()>>>> {
    Arc::new(Mutex::new(Some(tokio::spawn(async {
        if let Err(e) = start_server().await {
            error!("Server error: {}", e);
        }
    }))))
}

/// Stop the background server gracefully
pub async fn stop_server(handle: Arc<Mutex<Option<JoinHandle<()>>>>) {
    if let Some(handle) = handle.lock().await.take() {
        warn!("Initiating server shutdown...");
        handle.abort();

        match handle.await {
            Ok(()) => info!("Server stopped gracefully"),
            Err(e) if e.is_cancelled() => info!("Server task cancelled"),
            Err(e) => error!("Server task panicked: {:?}", e),
        }
    }
}
