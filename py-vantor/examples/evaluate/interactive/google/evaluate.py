# pylint: disable=wrong-import-position
from __future__ import annotations

import asyncio
import contextvars
from typing import Any

from vantor.evaluate import EvalOrchestrator, EvalScenario

from ..shared import get_shared_config, teardown
from .agent import GoogleAgentService, build_agent_service


def simulated_user_turn(
    initial_query: str,
    agent_response: Any,
    history: list[dict[str, Any]],
) -> str:
    del initial_query

    if len(history) >= 2:
        return "DONE"

    response_text = str(agent_response).lower()
    if "step" not in response_text:
        return "Give me concrete step-by-step actions and end with DONE when complete."
    return "Add one risk to watch for and then return DONE."


class GoogleEvalOrchestrator(EvalOrchestrator):
    """Bridge the sync eval runner to one persistent ADK async runtime."""

    def __init__(self) -> None:
        config = get_shared_config()
        super().__init__(
            queue=config.queue,
            scenarios=config.scenarios,
            simulated_user_fn=simulated_user_turn,
        )
        self._runner = asyncio.Runner()
        self._service: GoogleAgentService = build_agent_service()

    def execute_agent_turn(self, scenario: EvalScenario, message: str) -> str:
        """Run each interactive turn on the same event loop and service instance."""
        del scenario
        return self._runner.run(self._service.run(message), context=contextvars.copy_context())

    def close(self) -> None:
        """Close the loop after evaluation completes."""
        self._runner.close()


def main() -> None:
    orchestrator = GoogleEvalOrchestrator()
    try:
        results = orchestrator.run()
    finally:
        orchestrator.close()
        teardown()

    print(
        f"\nScenarios : {results.metrics.total_scenarios}  "
        f"Passed    : {results.metrics.passed_scenarios}  "
        f"Pass rate : {results.metrics.overall_pass_rate:.0%}"
    )
    results.as_table(show_workflow=True)
    results.agent_summary_table()

    print("\nDetail for 'plan_weeknight_dinner':")
    detail = results.get_scenario_detail("plan_weeknight_dinner")
    detail.traces_as_table()
    detail.tasks_as_table()
    detail.agent_results_as_table(show_tasks=True)

    print("\nDetail for 'debug_api_timeout':")
    detail = results.get_scenario_detail("debug_api_timeout")
    detail.traces_as_table()
    detail.tasks_as_table()
    detail.agent_results_as_table(show_tasks=True)


if __name__ == "__main__":
    main()
