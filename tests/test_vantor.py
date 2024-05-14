from vantor import Vantor

import polars as pl
import pandas as pd
from numpy.typing import NDArray
import pytest
from vantor._vantor import MonitorProfile


def test_monitor_f64(array: NDArray):
    vantor = Vantor()
    profile: MonitorProfile = vantor.create_monitoring_profile(array)

    # assert features are relatively centered
    assert profile.features["feature_0"].center == pytest.approx(1.5, 0.1)
    assert profile.features["feature_1"].center == pytest.approx(2.5, 0.1)
    assert profile.features["feature_2"].center == pytest.approx(3.5, 0.1)


def test_monitor_f32(array: NDArray):
    # convert to float32
    array = array.astype("float32")

    vantor = Vantor()
    profile: MonitorProfile = vantor.create_monitoring_profile(array)

    # assert features are relatively centered
    assert profile.features["feature_0"].center == pytest.approx(1.5, 0.1)
    assert profile.features["feature_1"].center == pytest.approx(2.5, 0.1)
    assert profile.features["feature_2"].center == pytest.approx(3.5, 0.1)


def test_monitor_polars(array: NDArray):
    df = pl.from_numpy(array)
    vantor = Vantor()
    profile: MonitorProfile = vantor.create_monitoring_profile(df)

    # assert features are relatively centered
    assert profile.features["column_0"].center == pytest.approx(1.5, 0.1)
    assert profile.features["column_1"].center == pytest.approx(2.5, 0.1)
    assert profile.features["column_2"].center == pytest.approx(3.5, 0.1)


def test_monitor_pandas(array: NDArray):
    df = pd.DataFrame(array)
    vantor = Vantor()
    profile: MonitorProfile = vantor.create_monitoring_profile(df)

    # assert features are relatively centered
    assert profile.features["0"].center == pytest.approx(1.5, 0.1)
    assert profile.features["1"].center == pytest.approx(2.5, 0.1)
    assert profile.features["2"].center == pytest.approx(3.5, 0.1)


def test_fail(array: NDArray):
    vantor = Vantor()
    with pytest.raises(ValueError):
        vantor.create_monitoring_profile(data="fail")

    with pytest.raises(ValueError):
        vantor.create_monitoring_profile(array.astype("str"))


def test_int(array: NDArray):
    # convert to int32
    array = array.astype("int32")

    vantor = Vantor()
    profile: MonitorProfile = vantor.create_monitoring_profile(array)

    # assert features are relatively centered
    assert profile.features["feature_0"].center == pytest.approx(1.0, 0.1)
    assert profile.features["feature_1"].center == pytest.approx(2.0, 0.1)
    assert profile.features["feature_2"].center == pytest.approx(3.0, 0.1)


def test_data_profile_f64(array: NDArray):
    vantor = Vantor()
    profile: MonitorProfile = vantor.create_data_profile(array)

    # assert features are relatively centered
    print(profile.features)
    a


# def test_data_profile_f32(array: NDArray):
#    # convert to float32
#    array = array.astype("float32")
#
#    vantor = Vantor()
#    profile: MonitorProfile = vantor.create_monitoring_profile(array)
#
#    # assert features are relatively centered
#    assert profile.features["feature_0"].center == pytest.approx(1.5, 0.1)
#    assert profile.features["feature_1"].center == pytest.approx(2.5, 0.1)
#    assert profile.features["feature_2"].center == pytest.approx(3.5, 0.1)
#
#
# def test_data_profile_polars(array: NDArray):
#    df = pl.from_numpy(array)
#    vantor = Vantor()
#    profile: MonitorProfile = vantor.create_monitoring_profile(df)
#
#    # assert features are relatively centered
#    assert profile.features["column_0"].center == pytest.approx(1.5, 0.1)
#    assert profile.features["column_1"].center == pytest.approx(2.5, 0.1)
#    assert profile.features["column_2"].center == pytest.approx(3.5, 0.1)
#
#
# def test_data_profile_pandas(array: NDArray):
#    df = pd.DataFrame(array)
#    vantor = Vantor()
#    profile: MonitorProfile = vantor.create_monitoring_profile(df)
#
#    # assert features are relatively centered
#    assert profile.features["0"].center == pytest.approx(1.5, 0.1)
#    assert profile.features["1"].center == pytest.approx(2.5, 0.1)
#    assert profile.features["2"].center == pytest.approx(3.5, 0.1)
#
