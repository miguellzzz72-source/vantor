import pytest
from vantor.mock import VantorTestServer
from vantor.tracing import (
    BatchConfig,
    GrpcSpanExporter,
    get_tracer,
    init_tracer,
    shutdown_tracer,
)
from vantor.transport import GrpcConfig


@pytest.fixture()
def http_vantor_server():
    with VantorTestServer() as server:
        yield server


@pytest.fixture()
def kafka_vantor_server():
    with VantorTestServer(kafka=True) as server:
        yield server


@pytest.fixture()
def kafka_vantor_openai_server():
    with VantorTestServer(kafka=True, openai=True) as server:
        yield server


@pytest.fixture()
def rabbitmq_vantor_server():
    with VantorTestServer(rabbit_mq=True) as server:
        yield server


@pytest.fixture()
def vantor_grpc_openai_server():
    with VantorTestServer(openai=True, cleanup=False) as server:
        init_tracer(
            service_name="tracing-grpc",
            transport_config=GrpcConfig(),
            exporter=GrpcSpanExporter(),
            batch_config=BatchConfig(scheduled_delay_ms=200),
        )
        yield get_tracer("api-tracer"), server

        shutdown_tracer()
