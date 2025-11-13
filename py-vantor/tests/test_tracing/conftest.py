import pytest
from pydantic import BaseModel
from vantor.tracing import TestSpanExporter, get_tracer, init_tracer
from vantor.mock import VantorTestServer


class ChatInput(BaseModel):
    message: str
    user_id: int


class EventData(BaseModel):
    foo: str
    bar: int
    baz: float


@pytest.fixture(scope="session")
def http_vantor_server():
    with VantorTestServer() as server:
        yield server


@pytest.fixture(scope="session")
def span_exporter():
    """Create a fresh test span exporter for each test."""
    return TestSpanExporter()


@pytest.fixture(scope="session")
def tracer(http_vantor_server, span_exporter):
    """Initialize tracer with test exporter for each test."""
    init_tracer(name="test-service", exporter=span_exporter)
    return get_tracer("test-tracer")
