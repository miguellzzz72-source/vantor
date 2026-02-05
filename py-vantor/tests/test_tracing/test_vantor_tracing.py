import time

from opentelemetry import trace
from opentelemetry.sdk import trace as trace_sdk
from opentelemetry.sdk.trace.export import SimpleSpanProcessor
from vantor.mock import VantorTestServer
from vantor.tracing import VantorSpanExporter

provider = trace_sdk.TracerProvider()
provider.add_span_processor(SimpleSpanProcessor(VantorSpanExporter()))
trace.set_tracer_provider(provider)


tracer = trace.get_tracer("test.vantor.span.exporter")


def test_vantor_span_exporter():
    with VantorTestServer() as _server:
        with tracer.start_as_current_span("test-span-vantor-exporter") as span:
            span.set_attribute("test.attribute", "value1")
            time.sleep(0.1)  # Simulate work

        with tracer.start_as_current_span("test-span-vantor-exporter-2") as span:
            span.set_attribute("test.attribute", "value1")
            time.sleep(0.1)  # Simulate work
