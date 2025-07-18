import pytest
from vantor.mock import VantorTestServer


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
