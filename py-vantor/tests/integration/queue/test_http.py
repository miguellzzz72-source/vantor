import random
import tempfile
from pathlib import Path
import time
import pandas as pd
from vantor.client import (
    BinnedPsiFeatureMetrics,
    DriftRequest,
    HTTPConfig,
    VantorClient,
    TimeInterval,
)
from vantor.drift import Drifter, PsiDriftConfig
from vantor.queue import Feature, Features, VantorQueue
from vantor.types import DriftType

semver = f"{random.randint(0, 10)}.{random.randint(0, 10)}.{random.randint(0, 100)}"


def test_psi_monitor_pandas_http(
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

    # 2. Simulate records
    records = pandas_dataframe.to_dict(orient="records")
    for record in records:
        features = Features(
            features=[
                Feature.float(column_name, record[column_name])
                for column_name in pandas_dataframe.columns
            ]
        )
        # 3. Send records to Vantor
        queue["a"].insert(features)

    # 4. Shutdown the queue
    queue.shutdown()

    time.sleep(10)  # Wait for the data to be processed

    binned_records: BinnedPsiFeatureMetrics = client.get_binned_drift(
        DriftRequest(
            name=profile.config.name,
            space=profile.config.space,
            version=profile.config.version,
            time_interval=TimeInterval.FifteenMinutes,
            max_data_points=1000,
            drift_type=DriftType.Psi,
        )
    )

    assert binned_records is not None
