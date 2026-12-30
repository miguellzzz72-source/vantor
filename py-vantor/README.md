# Vantor for Python

The Python client provides data profiling, drift detection, tracing and agent evaluation using Vantor's Rust implementation. Build it from this directory with Python 3.10 or later and the Rust toolchain.

```sh
python -m pip install .
python -c "from vantor import Drifter; print(Drifter.__name__)"
```

For a running server, set `VANTOR_SERVER_URI` to its HTTP address. The default is `http://localhost:8000`. See the [server quickstart](https://github.com/miguellzzz72-source/vantor#run-the-server-locally) and [Python examples](https://github.com/miguellzzz72-source/vantor/tree/main/py-vantor/examples).
