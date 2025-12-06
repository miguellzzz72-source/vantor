from pathlib import Path

import pandas as pd
from vantor.client import GetProfileRequest, VantorClient
from vantor.drift import Drifter, PsiDriftConfig, SpcDriftConfig


def test_profile_download(
    http_vantor_server,
    tmp_path: Path,
    pandas_dataframe: pd.DataFrame,
    drift_config: SpcDriftConfig,
):
    vantor = Drifter()
    client = VantorClient()

    profile = vantor.create_drift_profile(pandas_dataframe, drift_config)
    client.register_profile(profile)

    profile_request = GetProfileRequest(
        name=profile.config.name,
        space=profile.config.space,
        version=profile.config.version,
        drift_type=profile.config.drift_type,
    )
    save_path = tmp_path / "profile.json"
    client.download_profile(profile_request, save_path)

    assert save_path.exists()


def test_profile_versions(
    http_vantor_server,
    pandas_dataframe: pd.DataFrame,
    drift_config: SpcDriftConfig,
    psi_drift_config: PsiDriftConfig,
):
    vantor = Drifter()
    client = VantorClient()

    profile = vantor.create_drift_profile(pandas_dataframe, drift_config)
    client.register_profile(profile)

    assert profile.config.version == "0.1.0"

    client.register_profile(profile)

    assert profile.config.version == "0.2.0"
    profile

    # test psi profile with same name, space - should
    psi_drift_config.name = drift_config.name
    psi_drift_config.space = drift_config.space

    psi_profile = vantor.create_drift_profile(pandas_dataframe, psi_drift_config)
    client.register_profile(psi_profile)

    assert psi_profile.config.version == "0.1.0"
