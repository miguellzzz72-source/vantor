import pytest
from unittest.mock import patch
from vantor import VantorObserver, ObservabilityMetrics
import time


@pytest.fixture
@patch("vantor.integrations.observer.Observer")
def vantor_observer(MockObserver):
    mock_observer = MockObserver.return_value
    vantor_observer = VantorObserver("repo", "name", "version")
    yield vantor_observer, mock_observer
    vantor_observer.stop()


def test_add_request(vantor_observer):
    vantor, mock_observer = vantor_observer
    vantor.add_request(("route", 0.1, "OK", 200))
    assert not vantor._queue.empty()
    request = vantor._queue.get()
    assert request == ("route", 0.1, "OK", 200)


def test_process_queue(vantor_observer):
    vantor, mock_observer = vantor_observer
    vantor.add_request(("route", 0.1, "OK", 200))
    time.sleep(2)  # Give some time for the background thread to process the queue
    mock_observer.increment.assert_called_with("route", 0.1, "OK", 200)


@patch("time.time", side_effect=[0, 31, 32])
def test_collect_and_reset_metrics(mock_time, vantor_observer):
    vantor, mock_observer = vantor_observer
    mock_observer.collect_metrics.return_value = ObservabilityMetrics(request_count=10)
    time.sleep(2)  # Give some time for the background thread to process the queue
    mock_observer.collect_metrics.assert_called_once()
    mock_observer.reset_metrics.assert_called_once()


def test_stop(vantor_observer):
    vantor, mock_observer = vantor_observer
    vantor.stop()
    assert not vantor._running
    assert not vantor._thread.is_alive()
