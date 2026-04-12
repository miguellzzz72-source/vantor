use crate::api::state::AppState;
use anyhow::{Context, Result};
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use vantor_types::{MessageRecord, VantorResponse, VantorServerError};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use tracing::instrument;

#[utoipa::path(
    post,
    path = "/vantor/message",
    request_body(content = serde_json::Value, description = "Message record (ServerRecords | TraceServerRecord | TagRecord)", content_type = "application/json"),
    responses(
        (status = 200, description = "Message queued", body = VantorResponse),
        (status = 500, description = "Internal server error", body = VantorServerError),
    ),
    tag = "messages",
    security(("bearer_token" = []))
)]
#[instrument(skip_all)]
pub async fn insert_message(
    State(data): State<Arc<AppState>>,
    Json(body): Json<MessageRecord>,
) -> Result<Json<VantorResponse>, (StatusCode, Json<VantorServerError>)> {
    match data.http_consumer_tx.send_async(body).await {
        Ok(_) => Ok(Json(VantorResponse {
            status: "success".to_string(),
            message: "Message queued for processing".to_string(),
        })),
        Err(e) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(VantorServerError::new(format!(
                "Failed to enqueue message: {e:?}"
            ))),
        )),
    }
}

pub async fn get_message_router(prefix: &str) -> Result<Router<Arc<AppState>>> {
    let result = catch_unwind(AssertUnwindSafe(|| {
        Router::new().route(&format!("{prefix}/message"), post(insert_message))
    }));

    match result {
        Ok(router) => Ok(router),
        Err(_) => {
            // panic
            Err(anyhow::anyhow!("Failed to create message router"))
                .context("Panic occurred while creating the router")
        }
    }
}
