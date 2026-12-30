use super::VantorSetupComponents;
use anyhow::{Context, Result as AnyhowResult};
use password_auth::generate_hash;
use sqlx::{Pool, Postgres};
use tracing::{info, instrument};
use vantor_auth::util::generate_recovery_codes_with_hashes;
use vantor_settings::DatabaseSettings;
use vantor_sql::{
    PostgresClient,
    sql::{schema::User, traits::UserSqlLogic},
};

impl VantorSetupComponents {
    async fn initialize_default_user(db_pool: &Pool<Postgres>) -> AnyhowResult<()> {
        // Check if any users exist
        let users = PostgresClient::get_users(db_pool)
            .await
            .context("❌ Failed to check existing users")?;

        // If users already exist, don't create a default user
        if !users.is_empty() {
            return Ok(());
        }

        // Create default admin user
        info!("Creating default admin user...");
        let default_username =
            std::env::var("VANTOR_DEFAULT_USERNAME").unwrap_or("admin".to_string());
        let default_password =
            std::env::var("VANTOR_DEFAULT_PASSWORD").unwrap_or("admin".to_string());
        let password_hash = password_auth::generate_hash(&default_password);

        let (_, hashed_recovery_codes) = generate_recovery_codes_with_hashes(1);

        // Create admin user with admin permissions
        let admin_user = User::new(
            default_username.clone(),
            password_hash,
            "admin".to_string(),
            hashed_recovery_codes, // recovery codes
            Some(vec!["read:all".to_string(), "write:all".to_string()]), // permissions
            Some(vec!["admin".to_string()]), // group_permissions
            Some("admin".to_string()), // role
            None,
        );

        // Insert the user
        PostgresClient::insert_user(db_pool, &admin_user)
            .await
            .context("❌ Failed to create default admin user")?;

        let (_, hashed_recovery_codes) = generate_recovery_codes_with_hashes(1);

        // create guest user
        let guest_user = User::new(
            "guest".to_string(),
            generate_hash("guest"),
            "default".to_string(),
            hashed_recovery_codes,
            Some(vec![
                "read:all".to_string(),
                "write:all".to_string(),
                "delete:all".to_string(),
            ]),
            Some(vec!["user".to_string()]),
            Some("guest".to_string()),
            None,
        );
        // Insert the user
        PostgresClient::insert_user(db_pool, &guest_user)
            .await
            .context("❌ Failed to create default guest user")?;

        info!("✅ Created default admin and guest user (change password on first login)",);

        Ok(())
    }
    #[instrument(skip_all)]
    pub(super) async fn setup_database(
        db_settings: &DatabaseSettings,
    ) -> AnyhowResult<Pool<Postgres>> {
        let db_pool = PostgresClient::create_db_pool(db_settings)
            .await
            .with_context(|| "Failed to create Postgres client")?;

        Self::initialize_default_user(&db_pool).await?;

        Ok(db_pool)
    }
}
