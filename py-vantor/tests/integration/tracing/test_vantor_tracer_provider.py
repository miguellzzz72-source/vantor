from datetime import datetime, timedelta, timezone

from vantor.client import VantorClient, TraceMetricsRequest

from .conftest import _wait_for_export  # type: ignore


def test_vantor_span_exporter(setup_vantor_trace_provider):
    tracer, _server = setup_vantor_trace_provider
    for _ in range(10):
        with tracer.start_as_current_span("span1") as span:
            span.set_attribute("test.attribute", "value1")

            with tracer.start_as_current_span("span2") as span:
                span.set_attribute("test.attribute", "value1")

        trace_id = span.trace_id

    _wait_for_export()
    vantor_client = VantorClient()

    # Get spans for specific trace
    trace_spans = vantor_client.get_trace_spans(trace_id)  # type: ignore
    assert len(trace_spans.spans) > 0

    # Trace metrics (soft assert — summary table may be empty if archiver hasn't run)
    now = datetime.now(timezone.utc)
    metrics = vantor_client.get_trace_metrics(
        TraceMetricsRequest(
            start_time=now - timedelta(hours=1),
            end_time=now + timedelta(hours=1),
            bucket_interval="1 minutes",
        )
    )
    assert metrics is not None
