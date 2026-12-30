use crate::api::state::AppState;
use anyhow::Result;
use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use std::sync::Arc;
use tracing::instrument;
use vantor_types::{MessageRecord, VantorResponse, VantorServerError};

#[utoipa::path(
    post,
    path = "/vantor/message",
    request_body(content = serde_json::Value, description = "Message record (ServerRecords | TraceServerRecord | TagRecord)", content_type = "application/json"),
    responses(
        (status = 200, description = "Message queued", body = VantorResponse),
        (status = 429, description = "Channel full, retry later", body = VantorServerError),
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
    data.enqueue(body)
        .map_err(|err| crate::api::ingest::http_error(err, "Failed to enqueue message"))?;
    Ok(Json(VantorResponse {
        status: "success".to_string(),
        message: "Message queued for processing".to_string(),
    }))
}

pub async fn get_message_router(prefix: &str) -> Result<Router<Arc<AppState>>> {
    super::super::build_routes("message", || {
        Router::new().route(&format!("{prefix}/message"), post(insert_message))
    })
}
