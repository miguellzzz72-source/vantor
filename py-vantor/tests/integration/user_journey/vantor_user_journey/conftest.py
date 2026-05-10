from __future__ import annotations

import uuid
from collections.abc import Generator

import pytest
from vantor.client import VantorClient
from vantor.mock import VantorTestServer

from .setup import VantorUserJourney, create_vantor_user_journey


@pytest.fixture()
def fast_agent_eval_env(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("VANTOR_QUEUE_PUBLISH_INTERVAL_SECS", "1")
    monkeypatch.setenv("GENAI_MAX_RETRIES", "8")
    monkeypatch.setenv("GENAI_TRACE_WAIT_TIMEOUT_SECS", "15")
    monkeypatch.setenv("GENAI_TRACE_RESCHEDULE_DELAY_SECS", "1")


@pytest.fixture()
def vantor_user_journey(
    fast_agent_eval_env: None,
    isolated_server_config,
) -> Generator[VantorUserJourney, None, None]:
    del fast_agent_eval_env
    run_id = uuid.uuid4().hex[:8]

    with VantorTestServer(**isolated_server_config):
        journey = create_vantor_user_journey(
            client=VantorClient(),
            run_id=run_id,
            profile_dir=isolated_server_config["base_path"] / "profiles",
        )
        try:
            yield journey
        finally:
            journey.shutdown()
