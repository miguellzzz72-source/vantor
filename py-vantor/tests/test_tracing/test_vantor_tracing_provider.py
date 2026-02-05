import time

from opentelemetry import trace
from vantor.mock import MockConfig, VantorTestServer
from vantor.tracing import TracerProvider

provider = TracerProvider(transport_config=MockConfig())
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
