use crate::api::grpc::serve_grpc;
use crate::api::middleware::metrics::metrics_app;
use crate::api::shutdown::{shutdown_metric_signal, termination_signal};
use crate::api::state::AppState;
use crate::lifecycle::supervise;
use crate::{ServeMode, create_app_state, create_http_router};
use anyhow::{Context, Result};
use axum::Router;
use futures::{FutureExt, stream::FuturesUnordered};
use std::env::{self, VarError};
use std::future::Future;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::info;

fn port(name: &str, default: u16) -> Result<u16> {
    match env::var(name) {
        Ok(value) => value
            .parse()
            .with_context(|| format!("Invalid port in {name}: {value}")),
        Err(VarError::NotPresent) => Ok(default),
        Err(error) => Err(error).with_context(|| format!("Cannot read {name}")),
    }
}

fn http_port() -> Result<u16> {
    port("VANTOR_SERVER_PORT", 8000)
}

fn address(port: u16) -> SocketAddr {
    (Ipv4Addr::UNSPECIFIED, port).into()
}

pub(crate) fn grpc_address() -> Result<SocketAddr> {
    port("VANTOR_GRPC_PORT", 50051).map(address)
}

fn metrics_address(http_port: u16) -> Result<SocketAddr> {
    http_port
        .checked_add(1)
        .map(address)
        .context("VANTOR_SERVER_PORT must be below 65535 to leave a port for metrics")
}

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
    let http = matches!(mode, ServeMode::Http | ServeMode::Both);
    let grpc = matches!(mode, ServeMode::Grpc | ServeMode::Both)
        .then(grpc_address)
        .transpose()?;
    let port = if http || metrics { http_port()? } else { 0 };
    let metrics = metrics.then(|| metrics_address(port)).transpose()?;
    let state = create_app_state().await?;

    let result = supervise(termination_signal(), |stop| {
        let listeners = FuturesUnordered::new();
        if http {
            let state = state.clone();
            let stop = stop.clone();
            listeners.push(
                async move {
                    let router = create_http_router(state).await?;
                    serve_router("HTTP", address(port), router, stop).await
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

    #[test]
    fn metrics_port_cannot_overflow() {
        assert_eq!(metrics_address(8000).unwrap().port(), 8001);
        assert_eq!(metrics_address(65534).unwrap().port(), 65535);
        assert!(metrics_address(65535).is_err());
    }
}
