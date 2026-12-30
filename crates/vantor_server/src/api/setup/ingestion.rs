use super::{TaskManager, VantorSetupComponents};
use anyhow::Result as AnyhowResult;
use sqlx::{Pool, Postgres};
use tracing::info;
#[cfg(any(
    feature = "rabbitmq",
    feature = "kafka",
    feature = "kafka-vendored",
    feature = "redis_events"
))]
use tracing::instrument;
use vantor_events::consumer::http::consumer::MessageConsumerManager;
#[cfg(any(feature = "kafka", feature = "kafka-vendored"))]
use vantor_settings::KafkaSettings;
use vantor_settings::VantorServerConfig;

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

impl VantorSetupComponents {
    pub(super) async fn start_ingestion(
        config: &VantorServerConfig,
        db_pool: &Pool<Postgres>,
        task_manager: &mut TaskManager,
    ) -> AnyhowResult<MessageConsumerManager> {
        let settings = &config.http_consumer_settings;
        let manager = MessageConsumerManager {
            server_record_tx: task_manager.channel(
                1000,
                settings.server_record_workers,
                |id, rx, shutdown| {
                    MessageConsumerManager::start_server_record_worker(
                        id,
                        rx,
                        db_pool.clone(),
                        shutdown,
                    )
                },
            ),
            trace_record_tx: task_manager.channel(
                500,
                settings.trace_workers,
                |id, rx, shutdown| {
                    MessageConsumerManager::start_trace_worker(id, rx, db_pool.clone(), shutdown)
                },
            ),
            tag_record_tx: task_manager.channel(200, settings.tag_workers, |id, rx, shutdown| {
                MessageConsumerManager::start_tag_worker(id, rx, db_pool.clone(), shutdown)
            }),
        };
        info!(
            records = settings.server_record_workers,
            traces = settings.trace_workers,
            tags = settings.tag_workers,
            "Started ingestion workers"
        );
        #[cfg(any(feature = "kafka", feature = "kafka-vendored"))]
        if let Some(settings) = &config.kafka_settings {
            Self::setup_kafka(settings, db_pool, task_manager).await?;
        }

        #[cfg(feature = "rabbitmq")]
        if let Some(settings) = &config.rabbitmq_settings {
            Self::setup_rabbitmq(settings, db_pool, task_manager).await?;
        }

        #[cfg(feature = "redis_events")]
        if let Some(settings) = &config.redis_settings {
            Self::setup_redis(settings, db_pool, task_manager.get_shutdown_receiver()).await?;
        }

        Ok(manager)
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
