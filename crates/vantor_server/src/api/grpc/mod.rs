pub mod auth;
pub mod dataset;
pub mod eval_scenario;
pub mod interceptor;
pub mod message;
use crate::api::state::AppState;
use anyhow::{Context, Result};
pub use auth::*;
pub use dataset::*;
pub use eval_scenario::*;
pub use message::*;
use std::sync::Arc;
use tonic::transport::Server;
use tonic_health::server::health_reporter;
use tonic_middleware::InterceptorFor;
use tonic_reflection::server::Builder;
use tracing::{info, instrument};
use vantor_tonic::AuthServiceServer;
use vantor_tonic::DatasetServiceServer;
use vantor_tonic::EvalScenarioServiceServer;
use vantor_tonic::MessageServiceServer;

#[instrument(skip_all)]
pub async fn start_grpc_server(state: Arc<AppState>) -> Result<()> {
    serve_grpc(
        state,
        vantor_runtime::listeners::grpc_address()?,
        crate::api::shutdown::shutdown_metric_signal(),
    )
    .await
}

pub(crate) async fn serve_grpc(
    state: Arc<AppState>,
    addr: std::net::SocketAddr,
    stop: impl std::future::Future<Output = ()> + Send + 'static,
) -> Result<()> {
    // Create health reporter
    let (health_reporter, health_service) = health_reporter();

    // Create services
    let message_service = MessageGrpcService::new(state.clone()).into_server();
    let dataset_service = DatasetGrpcService::new(state.clone()).into_server();
    let eval_scenario_service = EvalScenarioGrpcService::new(state.clone()).into_server();
    let auth_service = AuthServiceImpl::new(state.clone()).into_service();

    // Create auth interceptor
    let auth_interceptor = interceptor::AuthInterceptor::new(state.clone());

    // Mark services as serving
    health_reporter
        .set_serving::<MessageServiceServer<MessageGrpcService>>()
        .await;
    health_reporter
        .set_serving::<AuthServiceServer<AuthServiceImpl>>()
        .await;
    health_reporter
        .set_serving::<DatasetServiceServer<DatasetGrpcService>>()
        .await;
    health_reporter
        .set_serving::<EvalScenarioServiceServer<EvalScenarioGrpcService>>()
        .await;

    let reflection_service = Builder::configure()
        .register_encoded_file_descriptor_set(vantor_tonic::FILE_DESCRIPTOR_SET)
        .register_encoded_file_descriptor_set(tonic_health::pb::FILE_DESCRIPTOR_SET)
        .build_v1()
        .context("Failed to build gRPC reflection service")?;

    info!(%addr, "Starting gRPC server");

    Server::builder()
        .add_service(health_service)
        .add_service(reflection_service)
        .add_service(auth_service)
        .add_service(InterceptorFor::new(
            message_service,
            auth_interceptor.clone(),
        ))
        .add_service(InterceptorFor::new(
            dataset_service,
            auth_interceptor.clone(),
        ))
        .add_service(InterceptorFor::new(
            eval_scenario_service,
            auth_interceptor.clone(),
        ))
        .serve_with_shutdown(addr, stop)
        .await
        .with_context(|| format!("gRPC listener failed on {addr}"))?;

    Ok(())
}
