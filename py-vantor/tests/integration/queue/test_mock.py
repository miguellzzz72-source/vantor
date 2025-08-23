import random
import tempfile
from pathlib import Path

import pandas as pd
from vantor.client import HTTPConfig, VantorClient
from vantor.drift import Drifter, PsiDriftConfig
from vantor.mock import MockConfig
from vantor.queue import Feature, Features, VantorQueue
import time

semver = f"{random.randint(0, 10)}.{random.randint(0, 10)}.{random.randint(0, 100)}"


def test_mock_config(
    mock_environment,  # this will mock the HTTPConfig import
    http_vantor_server,
    pandas_dataframe: pd.DataFrame,
    psi_drift_config: PsiDriftConfig,
):
    vantor = Drifter()
    client = VantorClient()
    profile = vantor.create_drift_profile(pandas_dataframe, psi_drift_config)
    client.register_profile(profile)

    with tempfile.TemporaryDirectory() as temp_dir:
        path = Path(temp_dir) / "profile.json"
        profile.save_to_json(path)

        ### Workflow
        # 1. Create a VantorQueue from path
        queue = VantorQueue.from_path({"a": path}, HTTPConfig())

    # assert queue.running()
    time.sleep(10)

    # 2. Simulate records
    records = pandas_dataframe.to_dict(orient="records")
    for record in records[:10]:
        features = Features(
            features=[
                Feature.float(column_name, record[column_name])
                for column_name in pandas_dataframe.columns
            ]
        )
        # 3. Send records to Vantor
        queue["a"].insert(features)

    assert queue.running()

    # 4. Shutdown the queue
    queue.shutdown()

    time.sleep(10)

    assert isinstance(queue.transport_config, MockConfig)
    a


def _test_mock_config_kwargs():
    MockConfig(
        kafka_brokers="localhost:9092",
        kafka_topic="test_topic",
        kafka_compression_type="gzip",
    )
