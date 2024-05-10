from vantor import Vantor
import numpy as np


def test_vantor():
    array = np.random.rand(1_000_000, 200)
    features = [f"feat{i}" for i in range(200)]

    vantor = Vantor(features=features)
    profile = vantor.create_monitoring_profile(array)

    print(len(profile.features))


if __name__ == "__main__":
    test_vantor()
