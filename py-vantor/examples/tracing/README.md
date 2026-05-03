# Tracing examples

These examples show how to instrument a Python application with Vantor tracing.

## `instrumentor_example.py`

Demonstrates `VantorInstrumentor` — the recommended entry point for production
applications.

`VantorInstrumentor` registers Vantor as the **global OpenTelemetry
`TracerProvider`**.  This means any library that already emits OTel spans
(httpx, SQLAlchemy, FastAPI, gRPC, etc.) will automatically route those spans to
Vantor without per-library configuration.

### What the example covers

| Section | Concept |
|---------|---------|
| `instrument()` | Setup at startup — transport, batching, sampling, default attributes |
| `trace.get_tracer()` | Standard OTel API works after instrumentation |
| `get_tracer()` | Vantor tracer with `.span()` decorator |
| Nested spans | Child spans created inside a root span |
| Baggage | Propagating context across service boundaries |
| Default attributes | `env`, `version`, etc. stamped on every span automatically |
| `uninstrument()` | Clean shutdown, flushes export queue |

### Run it

```bash
# This example assumes you have a Vantor server running
cd py-vantor
uv run python examples/tracing/instrumentor_example.py
```

### `VantorInstrumentor` and `get_tracer`

Use `VantorInstrumentor` when you want to capture spans from third-party
libraries automatically. Use `get_tracer` when you only need to instrument your
own code after the provider is configured.

| | `VantorInstrumentor` | `get_tracer` |
|---|---|---|
| Sets global OTel provider | Yes | No |
| Third-party auto-instrumentation | Works automatically | Works automatically |
| Decorator support | Via `get_tracer()` | Via `get_tracer()` |
| Singleton guard | Built-in | Manual |
| Recommended for | Application entrypoints | Library / module-level use |
