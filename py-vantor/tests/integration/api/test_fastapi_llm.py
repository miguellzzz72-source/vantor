from fastapi.testclient import TestClient
from vantor.client import DriftRequest, VantorClient, TimeInterval
from vantor.types import DriftType

from tests.integration.api.conftest import PredictRequest

from .conftest import (
    create_and_register_drift_profile,
    create_http_app,
    create_kafka_app,
)


def test_api_kafka(kafka_vantor_server):
    # create the client
    vantor_client = VantorClient()

    # create the drift profile
    profile = create_and_register_drift_profile(
        client=vantor_client, name="kafka_test"
    )
    drift_path = profile.save_to_json()
