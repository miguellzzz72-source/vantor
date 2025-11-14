use crate::{exporter::TraceError, tracer::flush_tracer};
use opentelemetry_proto::tonic::collector::trace::v1::ExportTraceServiceRequest;
use opentelemetry_proto::transform::common::tonic::ResourceAttributesWithSchema;
use opentelemetry_proto::transform::trace::tonic::group_spans_by_resource_and_scope;
use opentelemetry_sdk::{
    error::{OTelSdkError, OTelSdkResult},
    trace::{SpanData, SpanExporter},
};
use vantor_events::producer::RustVantorProducer;
use vantor_events::queue::types::TransportConfig;
use vantor_state::app_state;
use vantor_types::{MessageRecord, TraceServerRecord};
use std::fmt;
use std::sync::Arc;
use tracing::{error, info, instrument};
pub struct VantorSpanExporter {
    space: String,
    name: String,
    version: String,
    producer: Arc<RustVantorProducer>,
}

impl fmt::Debug for VantorSpanExporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("VantorSpanExporter")
            .field("space", &self.space)
            .field("name", &self.name)
            .field("version", &self.version)
            .finish()
    }
}

impl VantorSpanExporter {
    pub fn new(
        space: String,
        name: String,
        version: String,
        transport_config: TransportConfig,
    ) -> Result<Self, TraceError> {
        let producer = app_state()
            .handle()
            .block_on(async { RustVantorProducer::new(transport_config).await })?;
        Ok(VantorSpanExporter {
            space,
            name,
            version,
            producer: Arc::new(producer),
        })
    }
}

impl SpanExporter for VantorSpanExporter {
    #[instrument(name = "VantorSpanExporter::export", skip_all)]
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        let producer = self.producer.clone(); // Requires RustVantorProducer: Clone
        let space = self.space.clone();
        let name = self.name.clone();
        let version = self.version.clone();

        let export_future = async move {
            // Note: No explicit type annotation here
            let resource_spans =
                group_spans_by_resource_and_scope(batch, &ResourceAttributesWithSchema::default());
            let req = ExportTraceServiceRequest { resource_spans };

            // Note: `self` is consumed by the async move block.
            let record = TraceServerRecord {
                request: req,
                space,
                name,
                version,
            };
            let message = MessageRecord::TraceServerRecord(record);

            // This fallible call requires the block to resolve to a Result
            producer.publish(message).await.map_err(|e| {
                let msg = format!("Failed to publish message to vantor: {}", e);
                error!("{}", msg);
                OTelSdkError::InternalFailure(msg)
            })?;

            // Explicitly return the Ok(()) that the outer spawn expects
            Ok(()) as Result<(), OTelSdkError>
        };

        let runtime_handle = app_state().handle();

        runtime_handle
            .spawn(export_future)
            .await
            .map_err(|e| OTelSdkError::InternalFailure(format!("Task spawn failed: {}", e)))?
    }

    fn shutdown(&mut self) -> OTelSdkResult {
        // Clean up resources if necessary
        info!("Shutting down VantorSpanExporter");
        flush_tracer()
            .map_err(|e| OTelSdkError::InternalFailure(format!("Failed to flush tracer: {}", e)))?;
        Ok(())
    }
}
