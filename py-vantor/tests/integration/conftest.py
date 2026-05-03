import uuid
from contextlib import suppress
from pathlib import Path

import pytest
from vantor.mock import VantorTestServer
from vantor.tracing import (
    BatchConfig,
    GrpcSpanExporter,
    VantorInstrumentor,
    get_tracer,
    shutdown_tracer,
)
from vantor.transport import GrpcConfig


@pytest.fixture()
def isolated_server_config(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
):
    token = uuid.uuid4().hex[:12]
    monkeypatch.setenv("KAFKA_TOPIC", f"vantor_monitoring_{token}")
    monkeypatch.setenv("RABBITMQ_QUEUE", f"vantor_monitoring_{token}")
    monkeypatch.setenv("REDIS_CHANNEL", f"vantor_monitoring_{token}")
    return {"base_path": tmp_path / f"vantor_storage_{token}"}


def _cleanup_tracing_state() -> None:
    if VantorInstrumentor._provider is not None or VantorInstrumentor._instance is not None:
        with suppress(Exception):
            VantorInstrumentor().uninstrument()

    with suppress(Exception):
        shutdown_tracer()

    VantorInstrumentor._instance = None
    VantorInstrumentor._provider = None

    # Reset the OTel global tracer provider so that fixtures which call
    # `trace.set_tracer_provider(...)` directly (e.g. setup_vantor_trace_provider)
    # do not leak a stale VantorTracerProvider — and its cached tracers — into
    # subsequent tests.
    from opentelemetry import trace

    with suppress(AttributeError):
        trace._TRACER_PROVIDER = None  # pylint: disable=protected-access
        trace._TRACER_PROVIDER_SET_ONCE._done = False  # pylint: disable=protected-access


@pytest.fixture(autouse=True)
def reset_vantor_tracing_state():
    _cleanup_tracing_state()
    yield
    _cleanup_tracing_state()


@pytest.fixture()
def http_vantor_server(isolated_server_config):
    with VantorTestServer(**isolated_server_config) as server:
        yield server


@pytest.fixture()
def kafka_vantor_server(isolated_server_config):
    with VantorTestServer(kafka=True, **isolated_server_config) as server:
        yield server


@pytest.fixture()
def kafka_vantor_openai_server(isolated_server_config):
    with VantorTestServer(kafka=True, openai=True, **isolated_server_config) as server:
        yield server


@pytest.fixture()
def rabbitmq_vantor_server(isolated_server_config):
    with VantorTestServer(rabbit_mq=True, **isolated_server_config) as server:
        yield server


@pytest.fixture()
def vantor_grpc_openai_server(isolated_server_config):
    with VantorTestServer(openai=True, **isolated_server_config) as server:
        VantorInstrumentor().instrument(
            service_name="tracing-grpc",
            transport_config=GrpcConfig(),
            exporter=GrpcSpanExporter(),
            batch_config=BatchConfig(scheduled_delay_ms=200),
        )
        yield get_tracer("api-tracer"), server

        shutdown_tracer()
