# type: ignore
import pandas as pd
import polars as pl
from numpy.typing import NDArray
from vantor.profile import DataProfile, DataProfiler


def test_multi_data_profile_with_correlation(
    polars_dataframe_multi_dtype_drift: pl.DataFrame,
):
    vantor = DataProfiler()
    profile: DataProfile = vantor.create_data_profile(
        polars_dataframe_multi_dtype_drift, compute_correlations=True
    )
    for features in profile.features.values():
        assert features.correlations is not None


def test_num_data_with_correlation(
    array: NDArray,
):
    vantor = DataProfiler()
    profile: DataProfile = vantor.create_data_profile(array, compute_correlations=True)
    for features in profile.features.values():
        assert features.correlations is not None


def test_string_data_with_correlation(
    pandas_categorical_dataframe: pd.DataFrame,
):
    vantor = DataProfiler()
    profile: DataProfile = vantor.create_data_profile(
        pandas_categorical_dataframe, compute_correlations=True
    )

    for features in profile.features.values():
        assert features.correlations is not None
