"""
Vantor queue and OpenTelemetry setup for the multi-agent CrewAI example.

Call order matters:
  1. VantorInstrumentor() at module load (before CrewAI imports)
  2. vantor_instrumentor.instrument(queue=...) after queue is built
  3. CrewAIInstrumentor().instrument() last — uses the vantor OTel provider

Requires:
  pip install crewai openinference-instrumentation-crewai
  GEMINI_API_KEY in environment
"""

from chromadb.telemetry.opentelemetry import tracer

import os
from pathlib import Path

from openinference.instrumentation.crewai import CrewAIInstrumentor  # type: ignore
from pydantic import BaseModel, ConfigDict
from vantor.agent import Prompt
from vantor.drift import AgentEvalProfile
from vantor.evaluate import TasksFile
from vantor.queue import VantorQueue
from vantor.tracing import VantorInstrumentor
from vantor.transport import GrpcConfig, MockConfig
from opentelemetry.sdk.trace import TracerProvider

_DIR = Path(__file__).parent

# Must be instantiated before any CrewAI / OTel code that calls
# get_tracer_provider(), so it can register as the global OTel provider.
vantor_instrumentor = VantorInstrumentor()


class Config(BaseModel):
    queue: VantorQueue
    researcher_prompt: Prompt
    analyst_prompt: Prompt
    instrumentor: VantorInstrumentor
    crewai_instrumentor: CrewAIInstrumentor

    model_config = ConfigDict(arbitrary_types_allowed=True)


def _transport():
    if os.getenv("APP_ENV") in ("staging", "production"):
        return GrpcConfig()
    return MockConfig()


def setup() -> Config:
    researcher_prompt = Prompt.from_path(_DIR / "researcher_prompt.yaml")
    analyst_prompt = Prompt.from_path(_DIR / "analyst_prompt.yaml")

    researcher_tasks = TasksFile.from_path(_DIR / "researcher_tasks.yaml")
    analyst_tasks = TasksFile.from_path(_DIR / "analyst_tasks.yaml")

    researcher_profile = AgentEvalProfile(alias="researcher", tasks=researcher_tasks)
    analyst_profile = AgentEvalProfile(alias="analyst", tasks=analyst_tasks)

    queue = VantorQueue.from_profile(
        profile=[researcher_profile, analyst_profile],
        transport_config=_transport(),
    )

    vantor_instrumentor.instrument(vantor_queue=queue)
    crewai_instrumentor = CrewAIInstrumentor()
    crewai_instrumentor.instrument(
        skip_dep_check=True,
        tracer_provider=TracerProvider(),
    )

    return Config(
        queue=queue,
        researcher_prompt=researcher_prompt,
        analyst_prompt=analyst_prompt,
        instrumentor=vantor_instrumentor,
        crewai_instrumentor=crewai_instrumentor,
    )


config = setup()
