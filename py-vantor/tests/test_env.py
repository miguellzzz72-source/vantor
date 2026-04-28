import os

import pytest
from vantor import GrpcConfig, VantorEnv, VantorQueue
from vantor.drift import AgentEvalProfile, AssertionTask, ComparisonOperator
from vantor.mock import MockConfig


@pytest.fixture(autouse=True)
def clean_offline_env():
    os.environ.pop("VANTOR_OFFLINE", None)
    yield
    os.environ.pop("VANTOR_OFFLINE", None)


def _minimal_profile() -> AgentEvalProfile:
    task = AssertionTask(
        id="check",
        context_path="response",
        operator=ComparisonOperator.NotEqual,
        expected_value="",
    )
    return AgentEvalProfile(tasks=[task], alias="test_offline")


def test_set_offline():
    assert not VantorEnv.is_offline()
    VantorEnv.set_offline()
    assert VantorEnv.is_offline()


def test_is_offline_reads_env_directly():
    os.environ["VANTOR_OFFLINE"] = "1"
    assert VantorEnv.is_offline()


def test_queue_uses_mock_when_offline():
    VantorEnv.set_offline()
    queue = VantorQueue.from_profile(
        profile=_minimal_profile(),
        transport_config=GrpcConfig(),
        wait_for_startup=True,
    )
    assert isinstance(queue.transport_config, MockConfig)
    queue.shutdown()
