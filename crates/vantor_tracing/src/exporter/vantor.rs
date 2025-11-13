use crate::exporter::TraceError;
use opentelemetry_proto::tonic::collector::trace::v1::ExportTraceServiceRequest;
use opentelemetry_proto::transform::common::tonic::ResourceAttributesWithSchema;
use opentelemetry_proto::transform::trace::tonic::group_spans_by_resource_and_scope;
use opentelemetry_sdk::{
    error::{OTelSdkError, OTelSdkResult},
    trace::{SpanData, SpanExporter},
};
use vantor_events::producer::RustVantorProducer;
use vantor_events::queue::types::TransportConfig;
use vantor_types::{MessageRecord, TraceServerRecord};
use std::fmt;
use tracing::{error, instrument};

pub struct VantorSpanExporter {
    space: String,
    name: String,
    version: String,
    producer: RustVantorProducer,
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
        let producer = vantor_state::block_on_safe(async {
            RustVantorProducer::new(transport_config).await
        })?;
        Ok(VantorSpanExporter {
            space,
            name,
            version,
            producer,
        })
    }
}

impl SpanExporter for VantorSpanExporter {
    #[instrument(name = "VantorSpanExporter::export", skip_all)]
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        let resource_spans =
            group_spans_by_resource_and_scope(batch, &ResourceAttributesWithSchema::default());
        let req = ExportTraceServiceRequest { resource_spans };
        let record = TraceServerRecord {
            request: req,
            space: self.space.clone(),
            name: self.name.clone(),
            version: self.version.clone(),
        };
        let message = MessageRecord::TraceServerRecord(record);
        self.producer.publish(message).await.map_err(|e| {
            let msg = format!("Failed to publish message to vantor: {}", e.to_string());
            error!("{}", msg);
            OTelSdkError::InternalFailure(msg)
        })?;

        Ok(())
    }

    fn shutdown(&mut self) -> OTelSdkResult {
        // Clean up resources if necessary
        Ok(())
    }
}
