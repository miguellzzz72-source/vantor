<p align="center">
<img src="./images/banner.jpg" alt="Vantor — observability and evaluation for AI applications">
</p>

# Vantor

[Vantor](https://github.com/miguellzzz72-source/vantor) is quality control for AI. It is an observability and evaluation platform for machine-learning and GenAI systems — monitoring, distributed tracing, and agent evaluation in one place.

- [x] Drift detection. Versioned profiles evaluated on a schedule — PSI for distribution shift, SPC control limits with WECO rules, and custom metrics. Alerts via Slack, OpsGenie, or console.
- [x] Distributed tracing. A drop-in OpenTelemetry tracer provider; send spans to Vantor, forward to an external collector, or both. Stored in Delta Lake for analytical queries.
- [x] Agent evaluation. Deterministic assertions, LLM judge tasks, and agent-specific checks. The same task graph runs offline before a release or online against sampled production traffic.
- [x] Bifrost data bridge. High-throughput transport between Python and Rust — sub-microsecond record insertion over gRPC or HTTP, with configurable queue backends.
- [x] Python client. A small `vantor-ml` package backed by Rust types through PyO3, keeping the API simple and the hot path fast.
- [x] Self-hostable. Run the server locally with Docker or deploy it to production.
- [x] MIT licensed.

![Vantor — offline evaluation](./images/offline_evaluation.png)

Watch "releases" of this repo to get notified of major updates.

## Documentation

For full documentation, visit [docs.vantor.dev/vantor](https://docs.vantor.dev/vantor/).

- [Installation](https://docs.vantor.dev/vantor/installation/) — install the Python client and connect to a server.
- [Server setup](https://docs.vantor.dev/vantor/server/) — run Vantor locally with Docker or deploy it.
- [Monitoring](https://docs.vantor.dev/vantor/monitoring/) — drift detection for traditional ML.
- [Tracing](https://docs.vantor.dev/vantor/tracing/overview/) — OpenTelemetry-compatible distributed tracing.
- [Agent evaluation](https://docs.vantor.dev/vantor/agents/overview/) — end-to-end evaluation for agentic systems.
- [Architecture](https://docs.vantor.dev/vantor/architecture/overview/) — components, data flow, and diagrams.

To contribute, read [CONTRIBUTING.md](./CONTRIBUTING.md).

## Community & Support

- [GitHub Issues](https://github.com/miguellzzz72-source/vantor/issues). Best for: bugs and feature requests.
- [GitHub Discussions](https://github.com/miguellzzz72-source/vantor/discussions). Best for: questions and discussion.
- [Documentation](https://docs.vantor.dev/vantor/). Best for: guides, API reference, and specs.

## How it works

The server is written in Rust. PostgreSQL holds recent operational data, while DataFusion reads long-term archives stored in Delta Lake for analytics. The Python package wraps Rust types through PyO3, so the public API stays small and the ingestion path stays fast. You instrument your application with the Python client; Vantor receives events over the Bifrost bridge, evaluates them against versioned profiles or evaluation tasks, and surfaces results through the server API and dashboards.

![Vantor — regression testing](./images/regression_testing.png)

**Architecture**

Vantor is a Cargo workspace of focused crates. A few of the core pieces:

- [vantor_server](./crates/vantor_server) — the HTTP and gRPC server that clients talk to.
- [vantor_client](./crates/vantor_client) — client integration used by the server and tooling.
- [vantor_observability](./crates/vantor_observability) — metrics and traces, with OpenTelemetry export.
- [vantor_tracing](./crates/vantor_tracing) — distributed trace storage and querying.
- [vantor_drift](./crates/vantor_drift) — drift profiles, PSI, SPC, and WECO rules.
- [vantor_evaluate](./crates/vantor_evaluate) — evaluation tasks, assertions, and LLM judges.
- [vantor_events](./crates/vantor_events) — event ingestion and processing.
- [vantor_dispatch](./crates/vantor_dispatch) — queue backends and task dispatch.
- [vantor_dataframe](./crates/vantor_dataframe) — Arrow/DataFusion-backed data frames.
- [vantor_sql](./crates/vantor_sql) / [vantor_state](./crates/vantor_state) — persistence and state management.
- [vantor_auth](./crates/vantor_auth) / [vantor_settings](./crates/vantor_settings) — authentication and configuration.
- [py-vantor](./py-vantor) — the PyO3 Python bindings published as `vantor-ml`.

#### Client libraries

| Language | Package | Install |
| --- | --- | --- |
| Python | [`vantor-ml`](./py-vantor) | `uv add vantor-ml` or `pip install vantor-ml` |
| Rust | [`vantor-client`](./crates/vantor_client) | `vantor-client = "0.26"` |

#### Getting started

Install the Python client and point it at a running server:

```bash
uv add vantor-ml
# or: pip install vantor-ml

export VANTOR_SERVER_URI=your_VANTOR_SERVER_URI
```

```python
import vantor
from vantor import Drifter
```

See the [installation guide](https://docs.vantor.dev/vantor/installation/) and [server setup](https://docs.vantor.dev/vantor/server/) for the full walkthrough.

## Badges

```md
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/Rust-2024-orange)](https://www.rust-lang.org/)
[![Python](https://img.shields.io/badge/Python-vantor--ml-blue)](./py-vantor)
```

## License

[Vantor](./LICENSE.md) is released under the MIT License.
