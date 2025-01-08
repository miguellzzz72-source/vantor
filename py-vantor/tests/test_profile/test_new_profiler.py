import pandas as pd
from vantor import DataType, RustVantorProfiler


def test_data_profile_pandas_mixed_type(
    pandas_dataframe_multi_type: pd.DataFrame,
):

    profile = RustVantorProfiler()
    profile.create_data_profile(pandas_dataframe_multi_type, DataType.Pandas)
    a
