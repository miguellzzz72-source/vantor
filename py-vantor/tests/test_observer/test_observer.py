import pytest
from unittest.mock import patch
from vantor import VantorObserver, ObservabilityMetrics
import time


@pytest.fixture
def vantor_observer():
    with patch("vantor.Observer") as MockObserver:
        mock_observer = MockObserver.return_value
        vantor_observer = VantorObserver("repo", "name", "version")
        yield vantor_observer, mock_observer
        vantor_observer.stop()


def test_add_request(vantor_observer):
    vantor, mock_observer = vantor_observer
    vantor.add_request_metrics("route", 0.1, "OK", 200)
    assert not vantor._queue.empty()
    request = vantor._queue.get()
    assert request == ("route", 0.1, "OK", 200)


def test_process_queue(vantor_observer) -> None:
    vantor_observer, mock_observer = vantor_observer
    vantor_observer.add_request_metrics("route", 0.1, "OK", 200)
    time.sleep(0.1)
    metrics: ObservabilityMetrics = vantor_observer._observer.collect_metrics()
    assert metrics.request_count == 1
    vantor_observer.stop()


@patch("time.time", side_effect=[time.time() + 40])
def test_collect_and_reset_metrics(mock_time, vantor_observer):
    vantor_observer, mock_observer = vantor_observer
    vantor_observer.add_request_metrics("route", 0.1, "OK", 200)
    time.sleep(0.1)  # Give some time for the background thread to process the queue
    metrics: ObservabilityMetrics = vantor_observer._observer.collect_metrics()

    # should be reset
    assert metrics is None


def test_stop(vantor_observer):
    vantor_observer, mock_observer = vantor_observer
    vantor_observer.stop()
    assert not vantor_observer._running
    assert not vantor_observer._thread.is_alive()
