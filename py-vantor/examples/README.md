# Vantor Python Examples

Runnable examples covering the three main Vantor workflows: data profiling, online drift monitoring, and offline GenAI evaluation.

## Prerequisites

- A running Vantor server (see [server setup](../docs/docs/server/index.md))
- Python 3.10+, managed via `uv`

```bash
# From py-vantor/
make setup.project   # builds the Rust extension and syncs Python deps
```

Point the client at your server:

```bash
export VANTOR_SERVER_URI=http://localhost:8000
export VANTOR_USERNAME=admin
export VANTOR_PASSWORD=admin
```

## Examples

| Directory | What it covers |
|-----------|---------------|
| [`profile/`](profile/) | Computing a `DataProfile` from a Pandas DataFrame |
| [`monitor/`](monitor/) | Online drift monitoring via a live FastAPI service |
| [`evaluate/`](evaluate/) | Offline batch GenAI evaluation with `AssertionTask` and `LLMJudgeTask` |

## Running an example

```bash
cd py-vantor
uv run python examples/profile/pandas_dataframe.py
uv run python examples/evaluate/customer_support.py
```

For the FastAPI monitor examples, a running server is required and the profile must be registered first — see the [`monitor/` README](monitor/README.md).
