from __future__ import annotations

import os
from functools import lru_cache
from pathlib import Path
from typing import Union

from pydantic import BaseModel, ConfigDict
from vantor.agent import Prompt
from vantor.drift import AgentEvalProfile
from vantor.evaluate import EvalScenarios, TasksFile
from vantor.queue import VantorQueue
from vantor.tracing import VantorInstrumentor
from vantor.transport import GrpcConfig, MockConfig

_BASE_DIR = Path(__file__).resolve().parent
TransportConfig = Union[GrpcConfig, MockConfig]


class SharedConfig(BaseModel):
    queue: VantorQueue
    prompt: Prompt
    scenarios: EvalScenarios
    instrumentor: VantorInstrumentor

    model_config = ConfigDict(arbitrary_types_allowed=True)


def _transport_config() -> TransportConfig:
    if os.getenv("APP_ENV") in {"staging", "production"}:
        return GrpcConfig()
    return MockConfig()


@lru_cache(maxsize=1)
def get_shared_config() -> SharedConfig:
    prompt = Prompt.from_path(_BASE_DIR / "prompt.yaml")
    tasks = TasksFile.from_path(_BASE_DIR / "tasks.yaml")
    scenarios = EvalScenarios.from_path(_BASE_DIR / "scenarios.jsonl")

    profile = AgentEvalProfile(alias="support_agent", tasks=tasks)
    queue = VantorQueue.from_profile(
        profile=[profile],
        transport_config=_transport_config(),
    )

    instrumentor = VantorInstrumentor()
    instrumentor.instrument(
        transport_config=_transport_config(),
        vantor_queue=queue,
    )

    return SharedConfig(
        queue=queue,
        prompt=prompt,
        scenarios=scenarios,
        instrumentor=instrumentor,
    )


def teardown_shared_config() -> None:
    try:
        config = get_shared_config()
    except Exception:  # noqa: BLE001 pylint: disable=broad-except
        return

    config.instrumentor.uninstrument()
    get_shared_config.cache_clear()
