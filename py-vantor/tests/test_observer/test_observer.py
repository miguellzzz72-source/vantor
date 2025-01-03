import time
from unittest.mock import patch

from vantor import ObservabilityMetrics, ServerRecords


def test_add_request(mock_kafka_producer, vantor_observer):
    vantor, mock_observer = vantor_observer
    vantor.add_request_metrics("route", 0.1, 200)
    assert not vantor._queue.empty()
    request = vantor._queue.get()
    assert request == ("route", 0.1, 200)


def test_process_queue(mock_kafka_producer, vantor_observer) -> None:
    vantor_observer, mock_observer = vantor_observer
    vantor_observer.add_request_metrics("route", 0.1, 200)
    time.sleep(0.1)
    metrics: ServerRecords = vantor_observer._observer.collect_metrics()
    record = metrics.records[0].record

    print(record.__class__.__name__)

    assert isinstance(record, ObservabilityMetrics)
    assert record.request_count == 1
    vantor_observer.stop()


@patch("time.time", side_effect=[time.time() + 40])
def test_collect_and_reset_metrics(
    mock_time,
    mock_kafka_producer,
    vantor_observer,
) -> None:
    vantor_observer, mock_observer = vantor_observer
    vantor_observer.add_request_metrics("route", 0.1, 200)
    time.sleep(0.1)  # Give some time for the background thread to process the queue
    metrics = vantor_observer._observer.collect_metrics()
    # should be reset
    assert metrics is None


def test_stop(mock_kafka_producer, vantor_observer):
    vantor_observer, mock_observer = vantor_observer
    vantor_observer.stop()
    assert not vantor_observer._running
