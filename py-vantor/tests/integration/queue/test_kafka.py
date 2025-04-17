import random
import time

import pandas as pd
from vantor.client import (
    BinnedSpcFeatureMetrics,
    DriftRequest,
    GetProfileRequest,
    VantorClient,
    TimeInterval,
)
from vantor.drift import Drifter, SpcDriftConfig
from vantor.queue import (
    DriftTransportConfig,
    Feature,
    Features,
    KafkaConfig,
    VantorQueue,
)
from vantor.test import VantorTestServer
from vantor.types import DriftType

semver = f"{random.randint(0, 10)}.{random.randint(0, 10)}.{random.randint(0, 100)}"


def _test_spc_monitor_pandas_kafka(
    pandas_dataframe: pd.DataFrame,
    drift_config: SpcDriftConfig,
):
    with VantorTestServer() as _:
        vantor = Drifter()
        client = VantorClient()

        profile = vantor.create_drift_profile(pandas_dataframe, drift_config)
        client.register_profile(profile)

        config = DriftTransportConfig(
            id="test",
            config=KafkaConfig(),
            drift_profile_request=GetProfileRequest(
                name=profile.config.name,
                version=profile.config.version,
                space=profile.config.space,
                drift_type=profile.config.drift_type,
            ),
        )
        queue = VantorQueue(config)
        records = pandas_dataframe.to_dict(orient="records")

        for record in records:
            features = Features(
                features=[
                    Feature.float("column_0", record["column_0"]),
                    Feature.float("column_1", record["column_1"]),
                    Feature.float("column_2", record["column_2"]),
                ]
            )
            queue.insert(features)

        queue.flush()
        time.sleep(10)

        binned_records: BinnedSpcFeatureMetrics = client.get_binned_drift(
            DriftRequest(
                name=profile.config.name,
                space=profile.config.space,
                version=profile.config.version,
                time_interval=TimeInterval.FifteenMinutes,
                max_data_points=1000,
                drift_type=DriftType.Spc,
            )
        )

        assert len(binned_records.features["column_0"].values) > 0
