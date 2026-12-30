mod database;
mod logging;
use crate::api::archive::DataArchiver;
use crate::api::polling::agent_poller::BackgroundAgentDriftManager;
use crate::api::polling::drift_poller::BackgroundDriftManager;
use anyhow::{Context, Result as AnyhowResult};
use flume::Sender;
use sqlx::{Pool, Postgres};
use std::sync::Arc;
use tracing::{info, instrument};
use vantor_dataframe::EvalScenarioService;
use vantor_dataframe::parquet::bifrost::manager::DatasetEngineManager;
use vantor_dataframe::parquet::tracing::dispatch::TraceDispatchService;
use vantor_dataframe::parquet::tracing::genai::GenAiSpanService;
use vantor_dataframe::parquet::tracing::service::{TraceSpanService, init_trace_span_service};
use vantor_dataframe::parquet::tracing::summary::TraceSummaryService;
use vantor_settings::{PollingSettings, VantorServerConfig, polling::AgentPollerSettings};

#[cfg(any(feature = "kafka", feature = "kafka-vendored"))]
use vantor_settings::KafkaSettings;

#[cfg(any(feature = "kafka", feature = "kafka-vendored"))]
use vantor_events::consumer::kafka::{
    KafkaConsumerManager, consumer::kafka_consumer::create_kafka_consumer,
};

#[cfg(feature = "rabbitmq")]
use vantor_events::consumer::rabbitmq::{
    RabbitMQConsumerManager, consumer::rabbitmq_consumer::create_rabbitmq_consumer,
};

#[cfg(feature = "rabbitmq")]
use vantor_settings::RabbitMQSettings;

#[cfg(feature = "redis_events")]
use vantor_events::consumer::redis::RedisConsumerManager;

use crate::api::task_manager::TaskManager;
use vantor_events::consumer::http::consumer::MessageConsumerManager;
use vantor_settings::events::HttpConsumerSettings;
use vantor_types::{ServerRecords, TagRecord, TraceCommitAnchor, TraceServerRecord};

type TraceServices = (
    Arc<TraceSpanService>,
    Arc<TraceSummaryService>,
    Arc<TraceDispatchService>,
    Arc<GenAiSpanService>,
    tokio::sync::mpsc::Receiver<Vec<TraceCommitAnchor>>,
);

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

        let http_consumer_manager = Self::setup_http_consumer_manager(
            &config.http_consumer_settings,
            &db_pool,
            &mut task_manager,
        )
        .await?;

        #[cfg(any(feature = "kafka", feature = "kafka-vendored"))]
        if let Some(settings) = &config.kafka_settings {
            Self::setup_kafka(settings, &db_pool, &mut task_manager).await?;
        }

        #[cfg(feature = "rabbitmq")]
        if let Some(settings) = &config.rabbitmq_settings {
            Self::setup_rabbitmq(settings, &db_pool, &mut task_manager).await?;
        }

        #[cfg(feature = "redis_events")]
        if let Some(settings) = &config.redis_settings {
            Self::setup_redis(settings, &db_pool, tokio_shutdown_rx.clone()).await?;
        }

        // Initialize Delta Lake trace services (retention is now handled inside the actor)
        let (
            trace_service,
            trace_summary_service,
            trace_dispatch_service,
            genai_service,
            commit_rx,
        ) = Self::start_trace_services(&config).await?;

        // Agent eval workers own the PR1 inbox path and also handle trace-only evals.
        Self::setup_background_genai_drift_workers(
            &db_pool,
            &config.genai_polling_settings,
            commit_rx,
            Arc::new(trace_service.query_service.clone()),
            tokio_shutdown_rx.clone(),
        )
        .await?;

        // Set up the background drift workers
        Self::setup_background_drift_workers(
            &db_pool,
            &config.polling_settings,
            tokio_shutdown_rx.clone(),
        )
        .await?;

        Self::setup_background_data_archive_worker(&db_pool, &config, &mut task_manager).await?;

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

    #[instrument(skip_all)]
    async fn start_trace_services(config: &Arc<VantorServerConfig>) -> AnyhowResult<TraceServices> {
        let compaction_hours = config.storage_settings.trace_compaction_interval_hours;
        let flush_secs = config.storage_settings.trace_flush_interval_secs;
        let refresh_secs = config.storage_settings.trace_refresh_interval_secs;

        let retention_days = Some(config.database_settings.trace_retention_period as u32);
        let (commit_tx, commit_rx) = tokio::sync::mpsc::channel::<Vec<TraceCommitAnchor>>(1024);
        let trace_service = init_trace_span_service(
            &config.storage_settings,
            compaction_hours,
            Some(flush_secs),
            retention_days,
            refresh_secs,
            Some(commit_tx),
        )
        .await
        .context("❌ Failed to initialize TraceSpanService")?;

        let trace_summary_service = Arc::new(
            TraceSummaryService::new(
                &trace_service.object_store,
                compaction_hours,
                trace_service.ctx.clone(),
                trace_service.catalog.clone(),
                refresh_secs,
            )
            .await
            .context("❌ Failed to initialize TraceSummaryService")?,
        );
        vantor_sql::sql::aggregator::init_trace_summary_service(trace_summary_service.clone())
            .context("❌ Failed to register TraceSummaryService")?;

        let trace_dispatch_service = Arc::new(
            TraceDispatchService::new(
                &trace_service.object_store,
                trace_service.ctx.clone(),
                trace_service.catalog.clone(),
            )
            .await
            .context("❌ Failed to initialize TraceDispatchService")?,
        );
        let genai_service = Arc::new(
            GenAiSpanService::new(
                &trace_service.object_store,
                compaction_hours,
                trace_service.ctx.clone(),
                trace_service.catalog.clone(),
                refresh_secs,
                retention_days,
            )
            .await
            .context("❌ Failed to initialize GenAiSpanService")?,
        );
        trace_service.register_genai_tx(genai_service.engine_tx.clone());
        info!("✅ Started GenAiSpanService");

        Ok((
            trace_service,
            trace_summary_service,
            trace_dispatch_service,
            genai_service,
            commit_rx,
        ))
    }
    #[instrument(skip_all)]
    async fn start_eval_scenario_service(
        config: &Arc<VantorServerConfig>,
    ) -> AnyhowResult<Arc<EvalScenarioService>> {
        let service = EvalScenarioService::new(&config.storage_settings)
            .await
            .context("❌ Failed to initialize EvalScenarioService")?;
        info!("✅ Started EvalScenarioService");
        Ok(Arc::new(service))
    }

    async fn setup_background_data_archive_worker(
        db_pool: &Pool<Postgres>,
        config: &Arc<VantorServerConfig>,
        task_manager: &mut TaskManager,
    ) -> AnyhowResult<()> {
        // Clone needed values for the worker task
        let pool = db_pool.clone();
        let config_clone = config.clone();
        let shutdown_rx = task_manager.get_shutdown_receiver();

        // Spawn the worker directly through the task manager
        task_manager.spawn(DataArchiver::start_worker(
            0,
            pool,
            config_clone,
            shutdown_rx,
        ));

        info!("✅ Started data archive workers");
        Ok(())
    }
    #[cfg(any(feature = "kafka", feature = "kafka-vendored"))]
    #[instrument(skip_all)]
    async fn setup_kafka(
        settings: &KafkaSettings,
        db_pool: &Pool<Postgres>,
        task_manager: &mut TaskManager,
    ) -> AnyhowResult<()> {
        let num_consumers = settings.num_workers;

        for id in 0..num_consumers {
            let consumer = create_kafka_consumer(settings, None).await?;
            let kafka_pool = db_pool.clone();
            let shutdown_rx = task_manager.get_shutdown_receiver();

            task_manager.spawn(async move {
                KafkaConsumerManager::start_worker(id, consumer, kafka_pool, shutdown_rx).await;
            });
        }

        tracing::debug!("✅ Started {} Kafka workers", num_consumers);

        Ok(())
    }

    /// Helper to setup the rabbitmq consumer
    ///
    /// Arguments:
    /// * `settings` - The rabbitmq settings to use for the consumer
    /// * `db_settings` - The database settings to use for the consumer
    /// * `db_client` - The database client to use for the consumer
    /// * `task_manager` - The task manager to use for the consumer
    ///
    /// Returns:
    /// * `AnyhowResult<()>` - The result of the setup
    #[cfg(feature = "rabbitmq")]
    #[instrument(skip_all)]
    async fn setup_rabbitmq(
        settings: &RabbitMQSettings,
        db_pool: &Pool<Postgres>,
        task_manager: &mut TaskManager,
    ) -> AnyhowResult<()> {
        let num_consumers = settings.num_consumers;

        for id in 0..num_consumers {
            let consumer = create_rabbitmq_consumer(settings).await?;
            let rabbit_db_pool = db_pool.clone();
            let shutdown_rx = task_manager.get_shutdown_receiver();

            task_manager.spawn(async move {
                RabbitMQConsumerManager::start_worker(id, consumer, rabbit_db_pool, shutdown_rx)
                    .await;
            });
        }

        info!("✅ Started {} RabbitMQ workers", num_consumers);

        Ok(())
    }

    #[instrument(skip_all)]
    async fn setup_http_consumer_manager(
        settings: &HttpConsumerSettings,
        db_pool: &Pool<Postgres>,
        task_manager: &mut TaskManager,
    ) -> AnyhowResult<MessageConsumerManager> {
        let (server_tx, server_rx) = flume::bounded::<ServerRecords>(1000);
        for id in 0..settings.server_record_workers {
            let rx = server_rx.clone();
            let pool = db_pool.clone();
            let shutdown = task_manager.get_shutdown_receiver();
            task_manager.spawn(async move {
                MessageConsumerManager::start_server_record_worker(id, rx, pool, shutdown).await;
            });
        }

        let (trace_tx, trace_rx) = flume::bounded::<TraceServerRecord>(500);
        for id in 0..settings.trace_workers {
            let rx = trace_rx.clone();
            let pool = db_pool.clone();
            let shutdown = task_manager.get_shutdown_receiver();
            task_manager.spawn(async move {
                MessageConsumerManager::start_trace_worker(id, rx, pool, shutdown).await;
            });
        }

        let (tag_tx, tag_rx) = flume::bounded::<TagRecord>(200);
        for id in 0..settings.tag_workers {
            let rx = tag_rx.clone();
            let pool = db_pool.clone();
            let shutdown = task_manager.get_shutdown_receiver();
            task_manager.spawn(async move {
                MessageConsumerManager::start_tag_worker(id, rx, pool, shutdown).await;
            });
        }

        info!(
            "✅ Started message consumers: {} server-record, {} trace, {} tag",
            settings.server_record_workers, settings.trace_workers, settings.tag_workers
        );

        Ok(MessageConsumerManager {
            server_record_tx: server_tx,
            trace_record_tx: trace_tx,
            tag_record_tx: tag_tx,
        })
    }

    /// Helper to setup the background drift worker
    /// This worker will continually run and check for drift jobs
    /// to run based on their schedules
    ///
    /// Arguments:
    /// * `db_client` - The database client to use for the worker
    /// * `db_settings` - The database settings to use for the worker
    /// * `poll_settings` - The polling settings to use for the worker
    /// * `shutdown_rx` - The shutdown receiver to use for the worker
    ///
    /// Returns:
    /// * `AnyhowResult<()>` - The result of the setup
    #[instrument(skip_all)]
    async fn setup_background_drift_workers(
        db_pool: &Pool<Postgres>,
        poll_settings: &PollingSettings,
        shutdown_rx: tokio::sync::watch::Receiver<()>,
    ) -> AnyhowResult<()> {
        BackgroundDriftManager::start_workers(db_pool, poll_settings, shutdown_rx).await?;
        info!("✅ Started background workers");

        Ok(())
    }

    /// Helper to setup the background GenAI drift worker
    /// This worker will continually run and check if there are any drift records to process
    /// and will run the GenAI drift evaluation jobs
    ///
    /// Arguments:
    /// * `db_client` - The database client to use for the worker
    /// * `db_settings` - The database settings to use for the worker
    /// * `poll_settings` - The polling settings to use for the worker
    /// * `shutdown_rx` - The shutdown receiver to use for the worker
    ///
    /// Returns:
    /// * `AnyhowResult<()>` - The result of the setup
    #[instrument(skip_all)]
    async fn setup_background_genai_drift_workers(
        db_pool: &Pool<Postgres>,
        poll_settings: &AgentPollerSettings,
        commit_rx: tokio::sync::mpsc::Receiver<Vec<TraceCommitAnchor>>,
        trace_query: Arc<vantor_dataframe::parquet::tracing::queries::TraceQueries>,
        shutdown_rx: tokio::sync::watch::Receiver<()>,
    ) -> AnyhowResult<()> {
        BackgroundAgentDriftManager::start_workers(
            db_pool,
            poll_settings,
            commit_rx,
            trace_query,
            shutdown_rx,
        )
        .await?;
        info!("✅ Started background genai workers");

        Ok(())
    }

    #[cfg(feature = "redis_events")]
    #[instrument(skip_all)]
    pub async fn setup_redis(
        settings: &vantor_settings::RedisSettings,
        db_pool: &Pool<Postgres>,

        shutdown_rx: tokio::sync::watch::Receiver<()>,
    ) -> AnyhowResult<()> {
        RedisConsumerManager::start_workers(settings, db_pool, shutdown_rx).await?;
        info!("✅ Started Redis workers");

        Ok(())
    }
}
