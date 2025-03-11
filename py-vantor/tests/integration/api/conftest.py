import numpy as np
import pandas as pd
import pytest
from fastapi import FastAPI, Request
from fastapi.testclient import TestClient
from pydantic import BaseModel
from vantor.alert import SpcAlertConfig
from vantor.client import GetProfileRequest, VantorClient
from vantor.drift import Drifter, SpcDriftConfig, SpcDriftProfile
from vantor.integrations.fastapi import VantorRouter
from vantor.queue import DriftTransportConfig, Feature, Features, KafkaConfig


def generate_data() -> pd.DataFrame:
    """Create a fake data frame for testing"""
    n = 10_000

    X_train = np.random.normal(-4, 2.0, size=(n, 4))

    col_names = []
    for i in range(0, X_train.shape[1]):
        col_names.append(f"feature_{i}")

    X = pd.DataFrame(X_train, columns=col_names)

    return X


@pytest.fixture
def drift_profile():
    data = generate_data()

    # create drift config (usually associated with a model name, repository name, version)
    config = SpcDriftConfig(
        repository="vantor",
        name="model",
        version="0.1.0",
        alert_config=SpcAlertConfig(features_to_monitor=data.columns.tolist()),
    )

    # create drifter
    drifter = Drifter()

    # create drift profile
    profile = drifter.create_drift_profile(data, config)

    # register the profile so we can obtain it during our drift transport configuration
    VantorClient().register_profile(profile)

    return profile


class TestResponse(BaseModel):
    message: str


class PredictRequest(BaseModel):
    feature_0: float
    feature_1: float
    feature_2: float
    feature_3: float

    def to_features(self) -> Features:
        return Features(
            features=[
                Feature.float("feature_0", self.feature_0),
                Feature.float("feature_1", self.feature_1),
                Feature.float("feature_2", self.feature_2),
                Feature.float("feature_3", self.feature_3),
            ]
        )


@pytest.fixture
def client(
    drift_profile: SpcDriftProfile,
) -> TestClient:

    config = KafkaConfig()
    app = FastAPI()

    transport = DriftTransportConfig(
        id="test",
        config=config,
        drift_profile_request=GetProfileRequest(
            name=drift_profile.config.name,
            repository=drift_profile.config.repository,
            version=drift_profile.config.version,
            drift_type=drift_profile.config.drift_type,
        ),
    )

    # define vantor router
    vantor_router = VantorRouter([transport])

    @vantor_router.post("/predict", response_model=TestResponse)
    async def predict(request: Request, payload: PredictRequest) -> TestResponse:
        request.state.vantor_data = payload.to_features()

        request.state.vantor_data = {
            transport.id: payload.to_features(),
        }

        return TestResponse(message="success")

    app.include_router(vantor_router)

    return TestClient(app)
