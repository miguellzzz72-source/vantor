from __future__ import annotations

from collections.abc import Generator
from contextlib import suppress
from typing import Any

import pytest
from vantor.drift import AgentEvalConfig, AgentEvalProfile
from vantor.evaluate import (
    AssertionTask,
    ComparisonOperator,
    EvalRecord,
    ImageMedia,
    TraceAssertion,
    TraceAssertionTask,
)
from vantor.mock import MockConfig
from vantor.queue import VantorQueue
from vantor.tracing import VantorInstrumentor, StdoutSpanExporter
from vantor.tracing import TestSpanExporter as _TestSpanExporter
from vantor.tracing import get_tracer, shutdown_tracer

SCENARIO_BAGGAGE = [{"vantor.eval.scenario_id": "ambient_scenario"}]


def _cleanup_tracing_state() -> None:
    if VantorInstrumentor._provider is not None or VantorInstrumentor._instance is not None:
        with suppress(Exception):
            VantorInstrumentor().uninstrument()

    with suppress(Exception):
        shutdown_tracer()

    VantorInstrumentor._instance = None
    VantorInstrumentor._provider = None


@pytest.fixture(autouse=True)
def reset_vantor_tracing_state() -> Generator[None, None, None]:
    _cleanup_tracing_state()
    yield
    _cleanup_tracing_state()


@pytest.fixture
def profile() -> AgentEvalProfile:
    return AgentEvalProfile(
        tasks=[
            TraceAssertionTask(
                id="trace_has_spans",
                assertion=TraceAssertion.trace_span_count(),
                operator=ComparisonOperator.GreaterThan,
                expected_value=0,
            )
        ],
        config=AgentEvalConfig(space="test", name="trace-agent"),
        alias="trace-agent",
    )


@pytest.fixture
def content_only_profile() -> AgentEvalProfile:
    return AgentEvalProfile(
        tasks=[
            AssertionTask(
                id="response_is_string",
                context_path="response",
                operator=ComparisonOperator.IsString,
                expected_value=True,
            )
        ],
        config=AgentEvalConfig(space="test", name="content-agent"),
        alias="content-agent",
    )


@pytest.fixture
def queue(profile: AgentEvalProfile, content_only_profile: AgentEvalProfile) -> VantorQueue:
    queue = VantorQueue.from_profile(
        profile=[profile, content_only_profile],
        transport_config=MockConfig(),
        wait_for_startup=True,
    )
    queue.enable_capture()
    return queue


@pytest.fixture
def span_exporter() -> _TestSpanExporter:
    return _TestSpanExporter(batch_export=False)


@pytest.fixture
def tracer(queue: VantorQueue, span_exporter: _TestSpanExporter) -> Any:
    instrumentor = VantorInstrumentor()
    instrumentor.instrument(
        transport_config=MockConfig(),
        exporter=span_exporter,
        vantor_queue=queue,
    )
    return get_tracer("test.attach_eval")


def _attr_value(span: Any, key: str) -> Any:
    return next((attribute.value for attribute in span.attributes if attribute.key == key), None)


def _exported_span(span_exporter: _TestSpanExporter, name: str) -> Any:
    return next(span for span in span_exporter.spans if span.span_name == name)


def test_attach_eval_anchors_record_to_span(
    tracer: Any,
    queue: VantorQueue,
    profile: AgentEvalProfile,
    span_exporter: _TestSpanExporter,
) -> None:
    with tracer.start_as_current_span("agent.callback") as span:
        span.attach_eval(
            profile_uid=profile.config.uid,
            context={"query": "plan dinner", "response": "tacos"},
        )
        captured_trace_id = span.trace_id
        captured_span_id = span.span_id

    records = queue.get_by_entity_uid(profile.config.uid).drain()
    assert len(records) == 1
    record = records[0]
    assert record.trace_id == captured_trace_id
    assert record.span_id == captured_span_id
    assert record.entity_uid == profile.config.uid
    assert record.context["query"] == "plan dinner"

    exported_span = _exported_span(span_exporter, "agent.callback")
    assert _attr_value(exported_span, "vantor.eval.record_uid") == record.uid
    assert _attr_value(exported_span, "vantor.eval.profile_uid") == profile.config.uid


def test_path_b_records_do_not_infer_trace_or_baggage(
    tracer: Any,
    queue: VantorQueue,
    content_only_profile: AgentEvalProfile,
) -> None:
    active_record = EvalRecord(
        profile_uid=content_only_profile.config.uid,
        context={"query": "weather", "response": "sunny"},
        record_id="active",
        tags=["explicit=1"],
    )
    with tracer.start_as_current_span("active-path-b", baggage=SCENARIO_BAGGAGE):
        queue.get_by_entity_uid(content_only_profile.config.uid).insert(active_record)

    with tracer.start_as_current_span("closed-before-insert", baggage=SCENARIO_BAGGAGE):
        pass

    after_record = EvalRecord(
        profile_uid=content_only_profile.config.uid,
        context={"query": "weather", "response": "sunny"},
        record_id="after",
    )
    queue.get_by_entity_uid(content_only_profile.config.uid).insert(after_record)

    records = sorted(
        queue.get_by_entity_uid(content_only_profile.config.uid).drain(),
        key=lambda record: record.record_id,
    )
    assert len(records) == 2
    assert [record.record_id for record in records] == ["active", "after"]
    for record in records:
        assert record.trace_id is None
        assert record.span_id is None
        assert "vantor.eval.scenario_id=ambient_scenario" not in record.tags
    assert records[0].tags == ["explicit=1"]


def test_get_by_entity_uid_raises_for_missing_profile(queue: VantorQueue) -> None:
    with pytest.raises(RuntimeError, match="missing-profile-uid"):
        queue.get_by_entity_uid("missing-profile-uid")


def test_attach_eval_raises_for_missing_profile_uid(
    tracer: Any,
    span_exporter: _TestSpanExporter,
) -> None:
    with pytest.raises(RuntimeError, match="missing-profile-uid"):
        with tracer.start_as_current_span("missing-profile") as span:
            span.attach_eval(
                profile_uid="missing-profile-uid",
                context={"query": "x"},
            )

    exported_span = _exported_span(span_exporter, "missing-profile")
    assert _attr_value(exported_span, "vantor.eval.record_uid") is None
    assert _attr_value(exported_span, "vantor.eval.profile_uid") is None


def test_get_by_entity_uid_raises_for_duplicate_profile_uid() -> None:
    shared_uid = "duplicate-profile-uid"
    first_config = AgentEvalConfig(space="test", name="dup-one")
    first_config.uid = shared_uid
    second_config = AgentEvalConfig(space="test", name="dup-two")
    second_config.uid = shared_uid
    task = AssertionTask(
        id="response_is_string",
        context_path="response",
        operator=ComparisonOperator.IsString,
        expected_value=True,
    )
    queue = VantorQueue.from_profile(
        profile=[
            AgentEvalProfile(tasks=[task], config=first_config, alias="dup-one"),
            AgentEvalProfile(tasks=[task], config=second_config, alias="dup-two"),
        ],
        transport_config=MockConfig(),
        wait_for_startup=True,
    )

    with pytest.raises(RuntimeError, match="multiple queues found"):
        queue.get_by_entity_uid(shared_uid)


def test_attach_eval_raises_without_queue(profile: AgentEvalProfile) -> None:
    instrumentor = VantorInstrumentor()
    instrumentor.instrument(
        transport_config=MockConfig(),
        exporter=_TestSpanExporter(batch_export=False),
    )
    tracer = get_tracer("test.no_queue")

    with pytest.raises(RuntimeError, match="queue"):
        with tracer.start_as_current_span("orphan") as span:
            span.attach_eval(
                profile_uid=profile.config.uid,
                context={"query": "x"},
            )


def test_callback_records_anchor_to_callback_span_not_parent(
    tracer: Any,
    queue: VantorQueue,
    profile: AgentEvalProfile,
) -> None:
    with tracer.start_as_current_span("runner"):
        pass

    with tracer.start_as_current_span("triage_callback") as triage:
        triage.attach_eval(
            profile_uid=profile.config.uid,
            context={"agent": "triage"},
        )
        triage_trace_id = triage.trace_id
        triage_span_id = triage.span_id

    with tracer.start_as_current_span("responder_callback") as responder:
        responder.attach_eval(
            profile_uid=profile.config.uid,
            context={"agent": "responder"},
        )
        responder_trace_id = responder.trace_id
        responder_span_id = responder.span_id

    records = queue.get_by_entity_uid(profile.config.uid).drain()
    assert len(records) == 2
    by_agent = {record.context["agent"]: record for record in records}

    assert by_agent["triage"].trace_id == triage_trace_id
    assert by_agent["triage"].span_id == triage_span_id
    assert by_agent["responder"].trace_id == responder_trace_id
    assert by_agent["responder"].span_id == responder_span_id
    assert by_agent["triage"].span_id != by_agent["responder"].span_id


def test_two_attach_eval_calls_share_anchor(
    tracer: Any,
    queue: VantorQueue,
    profile: AgentEvalProfile,
) -> None:
    with tracer.start_as_current_span("multi_eval") as span:
        span.attach_eval(profile_uid=profile.config.uid, context={"step": 1})
        span.attach_eval(profile_uid=profile.config.uid, context={"step": 2})
        anchor_trace = span.trace_id
        anchor_span = span.span_id

    records = sorted(
        queue.get_by_entity_uid(profile.config.uid).drain(),
        key=lambda record: record.context["step"],
    )
    assert len(records) == 2
    assert records[0].trace_id == anchor_trace
    assert records[1].trace_id == anchor_trace
    assert records[0].span_id == anchor_span
    assert records[1].span_id == anchor_span
    assert records[0].uid != records[1].uid


def test_attach_eval_skips_unsampled_trace(
    queue: VantorQueue,
    profile: AgentEvalProfile,
) -> None:
    instrumentor = VantorInstrumentor()
    instrumentor.instrument(
        transport_config=MockConfig(),
        exporter=StdoutSpanExporter(batch_export=False),
        vantor_queue=queue,
        sample_ratio=0.0,
    )
    tracer = get_tracer("test.unsampled")

    with tracer.start_as_current_span("unsampled-trace") as span:
        span.attach_eval(profile_uid=profile.config.uid, context={"query": "x"})

    assert queue.get_by_entity_uid(profile.config.uid).drain() == []


def test_attach_eval_preserves_agent_workflow_metadata(
    tracer: Any,
    queue: VantorQueue,
    profile: AgentEvalProfile,
) -> None:
    media = [
        ImageMedia(
            id="chart",
            url="https://example.com/chart.png",
            mime_type="image/png",
        )
    ]

    with tracer.start_as_current_span("agent.callback", baggage=SCENARIO_BAGGAGE) as span:
        span.attach_eval(
            profile_uid=profile.config.uid,
            context={"query": "plan dinner", "response": "tacos"},
            record_id="turn-7",
            session_id="session-123",
            media=media,
            tags=["run_id=abc", "scenario_id=s1"],
        )

    records = queue.get_by_entity_uid(profile.config.uid).drain()
    assert len(records) == 1
    record = records[0]
    assert record.record_id == "turn-7"
    assert record.session_id == "session-123"
    assert record.media[0].id == "chart"
    assert "run_id=abc" in record.tags
    assert "scenario_id=s1" in record.tags
    assert "vantor.eval.scenario_id=ambient_scenario" not in record.tags
