use vantor_auth::auth::AuthManager;
use vantor_settings::VantorServerConfig;
use vantor_sql::PostgresClient;
use tokio::sync::watch;

pub struct AppState {
    pub db: PostgresClient,
    pub auth_manager: AuthManager,
    pub shutdown_tx: watch::Sender<()>,
    pub config: VantorServerConfig,
}
