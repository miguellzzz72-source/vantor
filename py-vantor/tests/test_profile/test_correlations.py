# type: ignore
from vantor import Profiler

import polars as pl
import pandas as pd
from numpy.typing import NDArray
import pytest
from vantor import DataProfile
from pathlib import Path


def test_data_profile_f64(array: NDArray):
    vantor = Profiler()
    profile: DataProfile = vantor.create_data_profile(array, compute_correlations=True)

    print(profile)
    a
