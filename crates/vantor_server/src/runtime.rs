use crate::api::grpc::serve_grpc;
use crate::api::middleware::metrics::metrics_app;
use crate::api::shutdown::{shutdown_metric_signal, termination_signal};
use crate::api::state::AppState;
use crate::{ServeMode, create_app_state, create_http_router};
use anyhow::{Context, Result};
use axum::Router;
use futures::{FutureExt, stream::FuturesUnordered};
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;
use vantor_runtime::listeners::{Listeners, address, http_port};
use vantor_runtime::supervise;

async fn serve_router(
    name: &str,
    address: SocketAddr,
    router: Router,
    stop: impl Future<Output = ()> + Send + 'static,
) -> Result<()> {
    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("Failed to bind {name} to {address}"))?;
    info!(%address, "Started {name}");
    axum::serve(listener, router)
        .with_graceful_shutdown(stop)
        .await
        .with_context(|| format!("{name} listener failed on {address}"))
}

/// Run a standalone HTTP server using caller-supplied state.
pub async fn start_http_server_with_state(state: Arc<AppState>) -> Result<()> {
    let router = create_http_router(state.clone()).await?;
    let result = serve_router(
        "HTTP",
        address(http_port()?),
        router,
        shutdown_metric_signal(),
    )
    .await;
    state.shutdown().await;
    result
}

/// Run the CLI's selected transports and Prometheus endpoint together.
pub async fn run_server(mode: ServeMode) -> Result<()> {
    serve(mode, true).await
}

/// Run embedded transports without installing a process-wide metrics recorder.
pub async fn start_server_with_mode(mode: ServeMode) -> Result<()> {
    serve(mode, false).await
}

async fn serve(mode: ServeMode, metrics: bool) -> Result<()> {
    let Listeners {
        http,
        grpc,
        metrics,
    } = Listeners::from_env(
        matches!(mode, ServeMode::Http | ServeMode::Both),
        matches!(mode, ServeMode::Grpc | ServeMode::Both),
        metrics,
    )?;
    let state = create_app_state().await?;

    let result = supervise(termination_signal(), |stop| {
        let listeners = FuturesUnordered::new();
        if let Some(address) = http {
            let state = state.clone();
            let stop = stop.clone();
            listeners.push(
                async move {
                    let router = create_http_router(state).await?;
                    serve_router("HTTP", address, router, stop).await
                }
                .boxed(),
            );
        }
        if let Some(address) = grpc {
            listeners.push(serve_grpc(state.clone(), address, stop.clone()).boxed());
        }
        if let Some(address) = metrics {
            listeners.push(
                async move { serve_router("metrics", address, metrics_app()?, stop).await }.boxed(),
            );
        }
        listeners
    })
    .await;
    state.shutdown().await;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn occupied_port_identifies_the_failed_listener() {
        let occupied = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = occupied.local_addr().unwrap();
        let error = serve_router("HTTP", address, Router::new(), std::future::pending())
            .await
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains(&format!("Failed to bind HTTP to {address}"))
        );
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::AddrInUse
        );
    }
}
