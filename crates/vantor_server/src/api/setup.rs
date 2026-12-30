mod database;
mod ingestion;
mod logging;
mod storage;
use crate::api::archive::DataArchiver;
use crate::api::polling::agent_poller::BackgroundAgentDriftManager;
use crate::api::polling::drift_poller::BackgroundDriftManager;
use anyhow::{Context, Result as AnyhowResult};
use flume::Sender;
use sqlx::{Pool, Postgres};
use std::sync::Arc;
use storage::TraceServices;
use tracing::info;
use vantor_dataframe::EvalScenarioService;
use vantor_dataframe::parquet::bifrost::manager::DatasetEngineManager;
use vantor_dataframe::parquet::tracing::dispatch::TraceDispatchService;
use vantor_dataframe::parquet::tracing::genai::GenAiSpanService;
use vantor_dataframe::parquet::tracing::service::TraceSpanService;
use vantor_dataframe::parquet::tracing::summary::TraceSummaryService;
use vantor_settings::VantorServerConfig;

use crate::api::task_manager::TaskManager;
use vantor_types::{ServerRecords, TagRecord, TraceCommitAnchor, TraceServerRecord};

pub struct VantorSetupComponents {
    pub server_config: Arc<VantorServerConfig>,
    pub db_pool: Pool<Postgres>,
    pub task_manager: TaskManager,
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

impl VantorSetupComponents {
    pub async fn new() -> AnyhowResult<Self> {
        let config = Arc::new(VantorServerConfig::new().await);

        if let Err(error) = logging::initialize() {
            tracing::warn!(%error, "Logging setup failed");
        }

        let db_pool = Self::setup_database(&config.database_settings).await?;

        let mut task_manager = TaskManager::new();
        let tokio_shutdown_rx = task_manager.get_shutdown_receiver();

        let http_consumer_manager =
            Self::start_ingestion(&config, &db_pool, &mut task_manager).await?;

        let TraceServices {
            trace_service,
            trace_summary_service,
            trace_dispatch_service,
            genai_service,
            commit_rx,
        } = Self::start_trace_services(&config).await?;

        // Agent eval workers own the PR1 inbox path and also handle trace-only evals.
        BackgroundAgentDriftManager::start_workers(
            &db_pool,
            &config.genai_polling_settings,
            commit_rx,
            Arc::new(trace_service.query_service.clone()),
            tokio_shutdown_rx.clone(),
        )
        .await?;

        // Set up the background drift workers
        BackgroundDriftManager::start_workers(
            &db_pool,
            &config.polling_settings,
            tokio_shutdown_rx.clone(),
        )
        .await?;

        task_manager.spawn(DataArchiver::start_worker(
            0,
            db_pool.clone(),
            config.clone(),
            tokio_shutdown_rx,
        ));

        // Initialize dataset engine manager
        let dataset_manager = Arc::new(
            DatasetEngineManager::new(&config.storage_settings)
                .await
                .context("Failed to initialize DatasetEngineManager")?,
        );
        task_manager.spawn(dataset_manager.start_reaper_loop(task_manager.get_shutdown_receiver()));
        task_manager
            .spawn(dataset_manager.start_discovery_loop(task_manager.get_shutdown_receiver()));
        info!("✅ Started DatasetEngineManager");

        let eval_scenario_service = Self::start_eval_scenario_service(&config).await?;

        Ok(Self {
            server_config: config,
            db_pool,
            task_manager,
            server_record_tx: http_consumer_manager.server_record_tx,
            trace_record_tx: http_consumer_manager.trace_record_tx,
            tag_record_tx: http_consumer_manager.tag_record_tx,
            trace_service,
            trace_summary_service,
            trace_dispatch_service,
            genai_service,
            dataset_manager,
            eval_scenario_service,
        })
    }
}
