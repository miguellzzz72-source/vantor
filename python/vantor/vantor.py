from typing import Union
from numpy.typing import NDArray, Optional, List
import polars as pl
import pandas as pd
from vantor.utils.logger import VantorLogger

from ._vantor import RustVantor  # pylint: disable=no-name-in-module

logger = VantorLogger.get_logger()


class Vantor:
    def __init__(self, features: Optional[List[str]] = None) -> None:
        """
        Vantor generates data profiles and monitoring profiles from arrays. Accepted
        array types include numpy arrays, polars dataframes and pandas dataframes.


        Args:
            feature_names:
                Optional list of feature names.
        """
        self._vantor = RustVantor(features)

    def _convert_data_to_array(
        self, data: Union[pl.DataFrame, pd.DataFrame, NDArray]
    ) -> NDArray:
        if isinstance(data, pl.DataFrame):
            return data.to_numpy()
        if isinstance(data, pd.DataFrame):
            return data.to_numpy()
        return data

    def create_data_profile(
        self,
        data: Union[pl.DataFrame, pd.DataFrame, NDArray],
    ) -> None:
        array = self._convert_data_to_array(data)

        return self._profiler.create_data_profile(array=array)

    def create_monitoring_profile(
        self,
        data: Union[pl.DataFrame, pd.DataFrame, NDArray],
    ) -> None:
        # convert data to numpy array
        array = self._convert_data_to_array(data)

        # get numpy array type
        dtype = array.dtype

        # check if numpy array is float32
        if dtype == "float32":
            return self._vantor.create_monitoring_profile32(array=array)

        if dtype == "float64":
            return self._vantor.create_monitoring_profile64(array=array)

        # if numpy array is integer, convert to float32
        if dtype in ["int8", "int16", "int32", "int64"]:
            logger.warning(
                "Vantor only supports float32 and float64 arrays. Converting integer array to float32."
            )
            array = array.astype("float32")
            return self._vantor.create_monitoring_profile32(array=array)

        return self._profiler.create_monitoring_profile(array=array)
