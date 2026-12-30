use crate::api::state::AppState;
use anyhow::Result;
use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use metrics::counter;
use std::sync::Arc;
use tracing::{error, instrument};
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
    // Map TrySendError to (is_full: bool) to unify the three typed channel arms
    let enqueue_result: Result<(), bool> = match body {
        MessageRecord::ServerRecords(r) => data
            .server_record_tx
            .try_send(r)
            .map_err(|e| matches!(e, flume::TrySendError::Full(_))),
        MessageRecord::TraceServerRecord(r) => data
            .trace_record_tx
            .try_send(r)
            .map_err(|e| matches!(e, flume::TrySendError::Full(_))),
        MessageRecord::TagServerRecord(r) => data
            .tag_record_tx
            .try_send(r)
            .map_err(|e| matches!(e, flume::TrySendError::Full(_))),
    };
    match enqueue_result {
        Ok(_) => Ok(Json(VantorResponse {
            status: "success".to_string(),
            message: "Message queued for processing".to_string(),
        })),
        Err(true) => {
            counter!("channel_full").increment(1);
            Err((
                StatusCode::TOO_MANY_REQUESTS,
                Json(VantorServerError::new(
                    "Service busy, retry later".to_string(),
                )),
            ))
        }
        Err(false) => {
            error!("Channel disconnected while enqueuing message");
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(VantorServerError::new(
                    "Failed to enqueue message".to_string(),
                )),
            ))
        }
    }
}

pub async fn get_message_router(prefix: &str) -> Result<Router<Arc<AppState>>> {
    super::super::build_routes("message", || {
        Router::new().route(&format!("{prefix}/message"), post(insert_message))
    })
}
