\
use opentelemetry_sdk::{trace::{SpanExporter, SpanData}, error::OTelSdkResult};


use crate::error::TraceError;

#[derive(Debug)]
pub struct VantorSpanExporter {}

impl SpanExporter for VantorSpanExporter {
    async fn export(&self, batch: Vec<SpanData>) -> OTelSdkResult {
        // Here you would implement the logic to export spans to Vantor
        for span in batch {
            // Convert SpanData to the format required by Vantor and send it
        }
        Ok(())
    }

    fn shutdown(&mut self) -> OTelSdkResult {
        // Clean up resources if necessary
        Ok(())
    }
}
