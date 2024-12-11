from typing import Optional, Union

from vantor.utils.logger import VantorLogger

from .._vantor import CommonCron, DriftType  # pylint: disable=no-name-in-module
from .custom import CustomDrifter
from .standard_drifter import StandardDrifter

logger = VantorLogger.get_logger()

CommonCrons = CommonCron()  # type: ignore

DrifterTypes = Union[CustomDrifter, StandardDrifter]


class Drifter:
    @staticmethod
    def build(drift_type: DriftType):
        if drift_type == DriftType.Custom:
            return CustomDrifter()
        return StandardDrifter(drift_type)
