from vantor import (
    CustomMetricServerRecord,
    PsiServerRecord,
    RecordType,
    ServerRecord,
    ServerRecords,
    SpcServerRecord,
)
from vantor.client import HTTPConfig
from vantor.queue import VantorProducer


def test_http_config():
    config = HTTPConfig(
        server_url="http://localhost:8000",
        username="test-username",
        password="test-password",
    )

    assert config.server_url == "http://localhost:8000"
    assert config.username == "test-username"
    assert config.password == "test-password"


def test_http_producer_spc():
    config = HTTPConfig(
        server_url="http://localhost:8000",
        username="test-username",
        password="test-password",
    )

    producer = VantorProducer(config)

    record = SpcServerRecord(
        name="test",
        repository="test",
        version="1.0.0",
        feature="test",
        value=0.1,
    )

    producer.publish(
        message=ServerRecords(
            records=[ServerRecord(record)],
            record_type=RecordType.Spc,
        )
    )
    producer.flush()


def test_http_producer_psi():
    config = HTTPConfig(
        server_url="http://localhost:8000",
        username="test-username",
        password="test-password",
    )

    producer = VantorProducer(config)

    record = PsiServerRecord(
        name="test",
        repository="test",
        version="1.0.0",
        feature="test",
        bin_id="test",
        bin_count=1,
    )

    producer.publish(
        message=ServerRecords(
            records=[ServerRecord(record)],
            record_type=RecordType.Spc,
        )
    )
    producer.flush()


def test_http_producer_custom():
    config = HTTPConfig(
        server_url="http://localhost:8000",
        username="test-username",
        password="test-password",
    )

    producer = VantorProducer(config)

    record = CustomMetricServerRecord(
        name="test",
        repository="test",
        version="1.0.0",
        metric="metric",
        value=0.1,
    )

    producer.publish(
        message=ServerRecords(
            records=[ServerRecord(record)],
            record_type=RecordType.Spc,
        )
    )

    producer.flush()
