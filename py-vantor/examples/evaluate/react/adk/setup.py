"""
Vantor queue, tracer, and instrumentor setup.

Import these into the other modules. This setup is identical to what
you would have in your production recipe service — no special eval config needed.
EvalOrchestrator switches the queue to local capture mode automatically.
"""

import os
from pathlib import Path
from typing import Union

from pydantic import BaseModel, ConfigDict
from vantor.agent import Prompt
from vantor.drift import AgentEvalProfile
from vantor.evaluate import TasksFile
from vantor.queue import VantorQueue
from vantor.tracing import VantorInstrumentor
from vantor.transport import GrpcConfig, MockConfig

_CWD = Path(__file__).parent


# Install VantorInstrumentor BEFORE any ADK code runs.
# ADK calls get_tracer_provider() when building agents — Vantor must be
# registered as the global OTel provider before that happens.
vantor_instrumentor = VantorInstrumentor()


class Config(BaseModel):
    queue: VantorQueue
    recipe_prompt: Prompt
    customer_prompt: Prompt
    instrumentor: VantorInstrumentor

    model_config = ConfigDict(arbitrary_types_allowed=True)


def _get_transport_config() -> Union[GrpcConfig, MockConfig]:
    app_env = os.getenv("APP_ENV", "local")
    if app_env in ("staging", "production"):
        return GrpcConfig()
    return MockConfig()


def setup() -> Config:
    recipe_prompt = Prompt.from_path(_CWD / "config" / "recipe_prompt.yaml")
    customer_prompt = Prompt.from_path(_CWD / "config" / "customer_prompt.yaml")
    tasks = TasksFile.from_path(_CWD / "config" / "receipe_tasks.yaml")

    profile = AgentEvalProfile(
        alias="recipe_agent",
        tasks=tasks,
    )

    queue = VantorQueue.from_profile(
        profile=[profile],
        transport_config=_get_transport_config(),
    )

    vantor_instrumentor.instrument(vantor_queue=queue)

    return Config(
        queue=queue,
        recipe_prompt=recipe_prompt,
        customer_prompt=customer_prompt,
        instrumentor=vantor_instrumentor,
    )


config = setup()
