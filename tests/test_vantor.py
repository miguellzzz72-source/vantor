from vantor import Vantor
import numpy as np


def test_vantor():
    array = np.random.rand(10_000, 100)
    features = [f"feat{i}" for i in range(100)]

    vantor = Vantor(features=features)
