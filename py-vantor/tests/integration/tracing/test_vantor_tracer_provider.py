import time

from vantor.client import VantorClient


def test_vantor_span_exporter(setup_vantor_trace_provider):
    tracer, _server = setup_vantor_trace_provider
    for _ in range(10):
        with tracer.start_as_current_span("span1") as span:
            span.set_attribute("test.attribute", "value1")

            with tracer.start_as_current_span("span2") as span:
                span.set_attribute("test.attribute", "value1")

        trace_id = span.trace_id

    time.sleep(0.3)
    vantor_client = VantorClient()
    trace_spans = vantor_client.get_trace_spans(trace_id)

    assert len(trace_spans.spans) > 0
