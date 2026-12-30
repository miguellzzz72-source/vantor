use crate::api::{error::ServerError, task_manager::TaskManager};

use axum::Json;
use axum::http::StatusCode;
use flume::Sender;
use sqlx::{Pool, Postgres};
use std::sync::Arc;
use tracing::error;
use vantor_auth::auth::AuthManager;
use vantor_dataframe::EvalScenarioService;
use vantor_dataframe::parquet::bifrost::manager::DatasetEngineManager;
use vantor_dataframe::parquet::tracing::dispatch::TraceDispatchService;
use vantor_dataframe::parquet::tracing::genai::GenAiSpanService;
use vantor_dataframe::parquet::tracing::service::TraceSpanService;
use vantor_dataframe::parquet::tracing::summary::TraceSummaryService;
use vantor_settings::VantorServerConfig;
use vantor_sql::sql::aggregator::shutdown_trace_cache;
use vantor_sql::sql::cache::entity_cache;
use vantor_types::{
    DriftType, ServerRecords, TagRecord, TraceServerRecord, contracts::VantorServerError,
};

pub struct AppState {
    pub db_pool: Pool<Postgres>,
    pub auth_manager: AuthManager,
    pub task_manager: TaskManager,
    pub config: Arc<VantorServerConfig>,
    pub server_record_tx: Sender<ServerRecords>,
    pub trace_record_tx: Sender<TraceServerRecord>,
    pub tag_record_tx: Sender<TagRecord>,
    pub trace_service: Arc<TraceSpanService>,
    pub trace_summary_service: Arc<TraceSummaryService>,
    pub trace_dispatch_service: Arc<TraceDispatchService>,
    pub genai_service: Arc<GenAiSpanService>,
    pub dataset_manager: Arc<DatasetEngineManager>,
    pub eval_scenario_service: Arc<EvalScenarioService>,
}

impl From<super::setup::VantorSetupComponents> for AppState {
    fn from(components: super::setup::VantorSetupComponents) -> Self {
        Self {
            db_pool: components.db_pool,
            task_manager: components.task_manager,
            auth_manager: AuthManager::new(
                &components.server_config.auth_settings.jwt_secret,
                &components.server_config.auth_settings.refresh_secret,
            ),
            config: components.server_config,
            server_record_tx: components.server_record_tx,
            trace_record_tx: components.trace_record_tx,
            tag_record_tx: components.tag_record_tx,
            trace_service: components.trace_service,
            trace_summary_service: components.trace_summary_service,
            trace_dispatch_service: components.trace_dispatch_service,
            genai_service: components.genai_service,
            dataset_manager: components.dataset_manager,
            eval_scenario_service: components.eval_scenario_service,
        }
    }
}

impl AppState {
    /// Shutdown the application gracefully
    pub async fn shutdown(&self) {
        self.task_manager.shutdown().await;
        shutdown_trace_cache(&self.db_pool)
            .await
            .unwrap_or_else(|e| {
                error!("Failed to shutdown trace cache: {:?}", e);
                0
            });
        self.trace_service.signal_shutdown().await;
        self.trace_summary_service.signal_shutdown().await;
        self.trace_dispatch_service.signal_shutdown().await;
        self.genai_service.signal_shutdown().await;
        self.dataset_manager.shutdown().await;
        self.eval_scenario_service.signal_shutdown().await;
        self.db_pool.close().await;
    }

    /// Get profile ID from UID with caching
    pub async fn get_entity_id_from_uid(&self, uid: &String) -> Result<i32, ServerError> {
        Ok(entity_cache()
            .get_entity_id_from_uid(&self.db_pool, uid)
            .await?)
    }

    pub async fn get_entity_id_for_request(
        &self,
        uid: &String,
    ) -> Result<i32, (StatusCode, Json<VantorServerError>)> {
        match self.get_entity_id_from_uid(uid).await {
            Ok(profile_id) => Ok(profile_id),
            Err(e) => {
                let error_msg = e.to_string();
                error!("Failed to get entity ID from UID: {:?}", e);
                Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(VantorServerError::new(format!(
                        "Failed to get entity ID from UID: {error_msg}"
                    ))),
                ))
            }
        }
    }

    pub async fn get_entity_id_from_space_name_version_drift_type(
        &self,
        space: &str,
        name: &str,
        version: &str,
        drift_type: &DriftType,
    ) -> Result<i32, ServerError> {
        Ok(entity_cache()
            .get_entity_id_from_space_name_version_drift_type(
                &self.db_pool,
                space,
                name,
                version,
                drift_type,
            )
            .await?)
    }

    pub async fn get_entity_id_for_request_from_args(
        &self,
        space: &str,
        name: &str,
        version: &str,
        drift_type: &DriftType,
    ) -> Result<i32, (StatusCode, Json<VantorServerError>)> {
        match self
            .get_entity_id_from_space_name_version_drift_type(space, name, version, drift_type)
            .await
        {
            Ok(profile_id) => Ok(profile_id),
            Err(e) => {
                let error_msg = e.to_string();
                error!(
                    "Failed to get entity ID from space, name, version, drift_type: {:?}",
                    e
                );
                Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(VantorServerError::new(format!(
                        "Failed to get entity ID from space, name, version, drift_type: {error_msg}"
                    ))),
                ))
            }
        }
    }
}
