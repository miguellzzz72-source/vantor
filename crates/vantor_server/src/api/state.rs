use flume::Sender;
use vantor_auth::auth::AuthManager;
use vantor_settings::VantorServerConfig;
use vantor_types::ServerRecords;
use sqlx::{Pool, Postgres};
use std::sync::Arc;
use tokio::sync::watch;

pub struct AppState {
    pub db_pool: Pool<Postgres>,
    pub auth_manager: AuthManager,
    pub shutdown_tx: watch::Sender<()>,
    pub config: Arc<VantorServerConfig>,
    pub http_consumer_tx: Sender<ServerRecords>,
}
