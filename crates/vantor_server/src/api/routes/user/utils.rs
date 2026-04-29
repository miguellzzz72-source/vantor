use crate::api::state::AppState;
use anyhow::Result;
/// Route for debugging information
use axum::{Json, http::StatusCode};
use vantor_sql::PostgresClient;
use vantor_sql::sql::schema::User;
use vantor_sql::sql::traits::UserSqlLogic;
use vantor_types::contracts::VantorServerError;
use std::sync::Arc;
use tracing::error;

/// Resuable function to get a user from the database
///
/// # Parameters
///
/// - `state` - The application state
/// - `username` - The username of the user to get
///
/// # Returns
///
/// Returns a `Result` containing either the user or an error
///
/// # Errors
///
/// Returns an error if the user is not found in the database
///
/// # Panics
///
/// Panics if the user cannot be retrieved from the database
pub async fn get_user(
    state: &Arc<AppState>,
    username: &str,
) -> Result<User, (StatusCode, Json<VantorServerError>)> {
    PostgresClient::get_user(&state.db_pool, username)
        .await
        .map_err(|e| {
            error!("Failed to get user from database: {}", e);
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(VantorServerError::get_user_error(e)),
            )
        })?
        .ok_or_else(|| {
            error!("User not found in database");
            (
                StatusCode::NOT_FOUND,
                Json(VantorServerError::user_not_found()),
            )
        })
}
