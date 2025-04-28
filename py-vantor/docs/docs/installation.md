You can install Vantor from any python package manager

=== "uv"

    ```console
    uv add vantor-ml
    ```

=== "pip"

    ```console
    pip install vantor-ml
    ```

## Importing

To use Vantor, simply import it in your Python script:

```python
import vantor

from vantor import Drifter
```

## Connect to Vantor Server

The Vantor python client is a client-side library that is meant to be used in conjunction with the Vantor server. To use the Vantor client, you need to set the `VANTOR_SERVER_URI` environment variable to point to your Vantor server. This can be done in your terminal or in your Python script.

```bash
export VANTOR_SERVER_URI=your_VANTOR_SERVER_URI
```

For more information on how to setup the Vantor server, refer to the Server documentation.