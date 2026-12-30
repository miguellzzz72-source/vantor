use super::state::AppState;
use axum::{Json, http::StatusCode};
use metrics::counter;
use vantor_runtime::channel::{EnqueueError, try_enqueue};
use vantor_types::{MessageRecord, VantorServerError};

impl AppState {
    pub(crate) fn enqueue(&self, record: MessageRecord) -> Result<(), EnqueueError> {
        match record {
            MessageRecord::ServerRecords(r) => try_enqueue(&self.server_record_tx, r),
            MessageRecord::TraceServerRecord(r) => try_enqueue(&self.trace_record_tx, r),
            MessageRecord::TagServerRecord(r) => try_enqueue(&self.tag_record_tx, r),
        }
        .inspect_err(|err| match err {
            EnqueueError::Full => counter!("channel_full").increment(1),
            EnqueueError::Disconnected => tracing::error!("Ingestion worker disconnected"),
        })
    }
}

pub(super) fn http_error(
    err: EnqueueError,
    failure: &str,
) -> (StatusCode, Json<VantorServerError>) {
    let (status, message) = match err {
        EnqueueError::Full => (StatusCode::TOO_MANY_REQUESTS, "Service busy, retry later"),
        EnqueueError::Disconnected => (StatusCode::INTERNAL_SERVER_ERROR, failure),
    };
    (status, Json(VantorServerError::new(message.to_owned())))
}
