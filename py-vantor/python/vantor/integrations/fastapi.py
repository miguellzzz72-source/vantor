import functools
from contextlib import asynccontextmanager
from typing import Any, AsyncGenerator, Awaitable, Callable, Union

from pydantic import BaseModel
from vantor import DriftProfile, MonitorQueue
from vantor.integrations.http import HTTPConfig
from vantor.integrations.kafka import KafkaConfig
from vantor.utils.logger import VantorLogger

logger = VantorLogger.get_logger()

try:
    from fastapi import APIRouter, BackgroundTasks, FastAPI, Request
    from fastapi.responses import JSONResponse
except ImportError as exc:
    raise ImportError(
        """FastAPI is not installed as a vantor extra. 
        Install vantor with the fastapi extra (vantor[fastapi]) to use the FastAPI integration."""
    ) from exc


class VantorMixin:
    def add_api_route(self, path: str, endpoint: Callable[..., Awaitable[Any]], **kwargs: Any) -> None:
        if "request" not in endpoint.__code__.co_varnames:
            raise ValueError("Request object must be passed to the endpoint function")

        assert issubclass(
            kwargs["response_model"], BaseModel
        ), "Response model must be specified as a Pydantic BaseModel"

        @functools.wraps(endpoint)
        async def wrapper(request: Request, *args: Any, **kwargs: Any) -> Any:
            # Call the original endpoint function and capture necessary values
            response_data = await endpoint(request, *args, **kwargs)

            response = JSONResponse(content=response_data.model_dump())
            background_tasks = BackgroundTasks()
            background_tasks.add_task(request.app.state.vantor_queue.insert, request.state.vantor_data)
            response.background = background_tasks

            return response

        super().add_api_route(path, wrapper, **kwargs)  # type: ignore


class VantorRouter(VantorMixin, APIRouter):
    def __init__(
        self,
        drift_profile: DriftProfile,
        config: Union[KafkaConfig, HTTPConfig],
        *args: Any,
        **kwargs: Any,
    ) -> None:
        @asynccontextmanager
        async def lifespan(app: FastAPI) -> AsyncGenerator[None, None]:
            """Lifespan event for vantor monitoring queue.

            Args:
                app:
                    FastAPI application instance.

            Yields:
                None
            """
            logger.info("Starting vantor queue.")
            app.state.vantor_queue = MonitorQueue(drift_profile, config)
            yield
            logger.info("Flushing vantor queue.")
            app.state.vantor_queue.flush()
            app.state.vantor_queue = None

        kwargs["lifespan"] = lifespan
        APIRouter.__init__(self, *args, **kwargs)
        VantorMixin.__init__(self)
