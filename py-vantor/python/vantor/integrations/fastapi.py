import functools
import time
from contextlib import asynccontextmanager
from typing import Any, AsyncGenerator, Awaitable, Callable, Union

from pydantic import BaseModel
from vantor import (
    MonitorQueue,
    PsiDriftProfile,
    VantorObserver,
    SpcDriftProfile,
)
from vantor.integrations.http import HTTPConfig
from vantor.integrations.kafka import KafkaConfig
from vantor.utils.logger import VantorLogger

logger = VantorLogger.get_logger()

try:
    from fastapi import APIRouter, BackgroundTasks, FastAPI, Request, Response
    from fastapi.responses import JSONResponse
    from starlette.middleware.base import BaseHTTPMiddleware
except ImportError as exc:
    raise ImportError(
        """FastAPI is not installed as a vantor extra. 
        Install vantor with the fastapi extra (vantor[fastapi]) to use the FastAPI integration."""
    ) from exc


class VantorMixin:
    def __init__(
        self,
        drift_profile: Union[SpcDriftProfile, PsiDriftProfile],
        config: Union[KafkaConfig, HTTPConfig],
    ) -> None:
        self._queue = MonitorQueue(drift_profile, config)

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
            background_tasks.add_task(self._queue.insert, request.state.vantor_data)
            response.background = background_tasks

            return response

        super().add_api_route(path, wrapper, **kwargs)  # type: ignore


class VantorRouter(VantorMixin, APIRouter):
    def __init__(
        self,
        drift_profile: Union[SpcDriftProfile, PsiDriftProfile],
        config: Union[KafkaConfig, HTTPConfig],
        *args: Any,
        **kwargs: Any,
    ) -> None:
        VantorMixin.__init__(self, drift_profile, config)

        @asynccontextmanager
        async def lifespan(app: FastAPI) -> AsyncGenerator[None, None]:
            """Lifespan event for vantor monitoring queue.

            Args:
                app:
                    FastAPI application instance.

            Yields:
                None
            """
            logger.info("Starting vantor queue")
            yield
            logger.info("Flushing vantor queue")
            self._queue.flush()

        kwargs["lifespan"] = lifespan
        APIRouter.__init__(self, *args, **kwargs)


class _VantorMiddleware:
    def __init__(self, observer: VantorObserver):
        self.observer = observer

    async def __call__(self, request: Request, call_next: Callable):
        start_time = time.time()
        response: Response = await call_next(request)
        process_time = time.time() - start_time

        self.observer.add_request_metrics(
            route=request.url.path,
            latency=process_time,
            status_code=response.status_code,
        )

        return response


class FastAPIVantorObserver:
    def __init__(
        self,
        drift_profile: Union[SpcDriftProfile],
        config: Union[KafkaConfig, HTTPConfig],
    ) -> None:
        self._observer = VantorObserver(
            repository=drift_profile.config.repository,
            name=drift_profile.config.name,
            version=drift_profile.config.version,
            config=config,
        )

    def observe(self, app: FastAPI) -> None:
        app.add_middleware(
            BaseHTTPMiddleware,
            dispatch=_VantorMiddleware(self._observer),
        )

        @asynccontextmanager
        async def lifespan(app: FastAPI) -> AsyncGenerator[None, None]:
            # Code to run when the application starts
            logger.info("Starting vantor observer.")
            yield
            # Code to run when the application shuts down
            logger.info("Shutting down vantor observer.")
            self._observer.stop()

        if app.router.lifespan_context:
            original_lifespan = app.router.lifespan_context

            @asynccontextmanager
            async def combined_lifespan(
                app: FastAPI,
            ) -> AsyncGenerator[None, None]:
                async with original_lifespan(app):
                    async with lifespan(app):
                        yield

            app.router.lifespan_context = combined_lifespan
        else:
            app.router.lifespan_context = lifespan
