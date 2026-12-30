use crate::api::state::AppState;
use anyhow::{Context, Result};
use std::sync::Arc;
use tokio::signal;
use tracing::error;

pub(crate) async fn termination_signal() -> Result<()> {
    #[cfg(unix)]
    let mut terminate = signal::unix::signal(signal::unix::SignalKind::terminate())
        .context("Failed to install SIGTERM handler")?;

    #[cfg(unix)]
    let terminate = terminate.recv();
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        signal = signal::ctrl_c() => signal.context("Failed to receive Ctrl+C"),
        _ = terminate => Ok(()),
    }
}

pub async fn shutdown_metric_signal() {
    if let Err(error) = termination_signal().await {
        error!(%error, "Failed to wait for shutdown");
    }
}

pub async fn shutdown_signal(app_state: Arc<AppState>) {
    shutdown_metric_signal().await;
    app_state.shutdown().await;
}
