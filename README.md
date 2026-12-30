# Vantor

Vantor helps teams track how machine-learning models and AI agents behave after deployment. Use a baseline dataset to detect feature drift, follow a request across OpenTelemetry spans, or run the same evaluation tasks against a test dataset and sampled production traffic.

| I want to… | Start here |
| --- | --- |
| Compare live feature distributions with a baseline | [PSI quickstart](docs/src/content/docs/monitoring/psi/quickstart.md) |
| Alert when a process moves outside its control limits | [SPC quickstart](docs/src/content/docs/monitoring/spc/quickstart.md) |
| Trace a request through an application | [Tracing guide](docs/src/content/docs/tracing/overview.mdx) |
| Evaluate agent responses and tool calls | [Agent evaluation](docs/src/content/docs/agents/overview.md) |

## Run the server locally

From the repository root, start the development PostgreSQL service. Its image includes the extensions used by the server. You need Docker Compose, a current stable Rust toolchain and the native build tools for the workspace, including CMake and the Protocol Buffers compiler.

```sh
docker compose up -d --build --wait postgres
cargo run --locked -p vantor-server -- --mode both
```

In a second terminal, check that the HTTP API is responding.

```sh
curl --fail http://localhost:8000/vantor/healthcheck
```

The response contains `alive` and the server version. The default listeners are HTTP on `8000`, gRPC on `50051`, and Prometheus at `http://localhost:8001/metrics`. Use `--mode http` or `--mode grpc` to run a single transport. The CLI serves metrics in all three modes, one port above `VANTOR_SERVER_PORT`. Set `VANTOR_GRPC_PORT` to change the gRPC port.

## Work with the Python client

The [Python package](py-vantor/) exposes the Rust profiling, drift and evaluation types through PyO3. When developing against this checkout, build the extension from source with Python 3.10 or later and the Rust toolchain.

```sh
cd py-vantor
python -m pip install .
python -c "from vantor import Drifter; print(Drifter.__name__)"
```

The HTTP client defaults to `http://localhost:8000`. Set `VANTOR_SERVER_URI` to connect to another instance. The [Python examples](py-vantor/examples/) include profiling a pandas DataFrame and submitting monitoring records.

## How the pieces fit together

The [server](crates/vantor_server/) accepts HTTP and gRPC requests. Both transports share application state and the same background workers. [PostgreSQL](crates/vantor_sql/) holds operational records. The [analytics layer](crates/vantor_dataframe/) uses Arrow, DataFusion and object storage for archived data and trace queries.

The [drift algorithms](crates/vantor_drift/) and [evaluation engine](crates/vantor_evaluate/) live outside the transport code. Start there to change how Vantor scores observations. For ingestion, start with the [event consumers](crates/vantor_events/). The [architecture guide](docs/src/content/docs/architecture/overview.mdx) follows the data through these modules.

## Development

Run `make test.unit` for the core Rust unit tests. Server integration tests need the development backends. See the [contribution guide](CONTRIBUTING.md) and the [server setup guide](docs/src/content/docs/server/index.md) for the full development workflow.

Vantor is distributed under the [MIT license](LICENSE.md).
