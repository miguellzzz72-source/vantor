from typing import Optional

from .._vantor import DriftServerRecord


class BaseProducer:
    """Base class for all producers."""

    def publish(self, record: DriftServerRecord) -> None:
        raise NotImplementedError

    def flush(self, timeout: Optional[float] = None) -> None:
        raise NotImplementedError

    @staticmethod
    def type() -> str:
        raise NotImplementedError
