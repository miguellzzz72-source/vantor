use vantor_sql::PostgresClient;
use vantor_events::consumer::metrics::ConsumerMetrics;
use std::sync::Arc;



pub struct AppState {
    pub db: PostgresClient,
    pub metrics: Arc<ConsumerMetrics>,
}
