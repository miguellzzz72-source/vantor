use crate::exporter::TraceError;
use crate::tracer::{CAPTURE_BUFFER, CAPTURE_BUFFER_MAX, CAPTURING};
use opentelemetry_proto::tonic::collector::trace::v1::ExportTraceServiceRequest;
use opentelemetry_proto::transform::common::tonic::ResourceAttributesWithSchema;
use opentelemetry_proto::transform::trace::tonic::group_spans_by_resource_and_scope;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::{
    error::{OTelSdkError, OTelSdkResult},
    trace::{SpanData, SpanExporter},
};
use std::sync::atomic::Ordering;

use vantor_events::producer::RustVantorProducer;
use vantor_events::queue::types::TransportConfig;
use vantor_state::app_state;
use vantor_types::{MessageRecord, TraceServerRecord};
use std::fmt;
use std::sync::Arc;
use tracing::{error, instrument, warn};

pub struct VantorSpanExporter {
    producer: Arc<RustVantorProducer>,
    resource: Resource,
}

impl fmt::Debug for VantorSpanExporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VantorSpanExporter").finish()
    }
}

impl VantorSpanExporter {
    pub fn new(transport_config: TransportConfig, resource: &Resource) -> Result<Self, TraceError> {
        let producer = app_state()
            .handle()
            .block_on(async { RustVantorProducer::new(transport_config).await })?;
        Ok(VantorSpanExporter {
            producer: Arc::new(producer),
            resource: resource.clone(),
        })
    }
}

impl SpanExporter for VantorSpanExporter {
    #[instrument(name = "VantorSpanExporter::export", skip_all)]
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        let producer = self.producer.clone();
        let resource = self.resource.clone();

        let export_future = async move {
            let resource_spans = group_spans_by_resource_and_scope(
                batch,
                &ResourceAttributesWithSchema::from(&resource),
            );
            let req = ExportTraceServiceRequest { resource_spans };
            let record = TraceServerRecord { request: req };

            if CAPTURING.load(Ordering::Acquire) {
                let (spans, _, _) = record
                    .to_records()
                    .map_err(|e| OTelSdkError::InternalFailure(e.to_string()))?;
                let mut buf = CAPTURE_BUFFER.write().unwrap_or_else(|p| p.into_inner());
                let available = CAPTURE_BUFFER_MAX.saturating_sub(buf.len());
                if available == 0 {
                    warn!(
                        "CAPTURE_BUFFER full ({} records); dropping new spans to prevent OOM",
                        CAPTURE_BUFFER_MAX
                    );
                } else {
                    if spans.len() > available {
                        warn!(
                            "CAPTURE_BUFFER near full; truncating batch from {} to {} spans",
                            spans.len(),
                            available
                        );
                    }
                    buf.extend(spans.into_iter().take(available));
                }
                return Ok(());
            }

            let message = MessageRecord::TraceServerRecord(record);

            producer.publish(message).await.map_err(|e| {
                let msg = format!("Failed to publish message to vantor: {}", e);
                error!("{}", msg);
                OTelSdkError::InternalFailure(msg)
            })?;

            Ok(()) as Result<(), OTelSdkError>
        };

        let runtime_handle = app_state().handle();
        runtime_handle
            .spawn(export_future)
            .await
            .map_err(|e| OTelSdkError::InternalFailure(format!("Task spawn failed: {}", e)))?
    }

    fn shutdown(&mut self) -> OTelSdkResult {
        Ok(())
    }
}
