use pyo3::{prelude::*, IntoPyObjectExt};
use vantor_contracts::DriftRequest;
use vantor_error::{PyVantorError, VantorError};
use vantor_events::producer::http::{HTTPClient, HTTPConfig, RequestType, Routes};
use vantor_types::DriftType;
use vantor_types::{
    custom::BinnedCustomMetrics, psi::BinnedPsiFeatureMetrics, spc::SpcDriftFeatures,
};
use std::sync::Arc;
use tokio::runtime::Runtime;

#[pyclass]
pub struct VantorClient {
    client: HTTPClient,
    rt: Arc<Runtime>,
}

#[pymethods]
impl VantorClient {
    #[new]
    #[pyo3(signature = (config))]
    pub fn new(config: &Bound<'_, PyAny>) -> PyResult<Self> {
        let rt = Arc::new(tokio::runtime::Runtime::new().unwrap());

        if config.is_instance_of::<HTTPConfig>() {
            let config = config.extract::<HTTPConfig>().unwrap();
            let client = rt
                .block_on(async { HTTPClient::new(config).await })
                .unwrap();
            Ok(VantorClient { client, rt })
        } else {
            Err(PyVantorError::new_err("Invalid config type"))
        }
    }

    pub fn get_drift<'py>(
        &mut self,
        py: Python<'py>,
        drift_request: DriftRequest,
    ) -> PyResult<Bound<'py, PyAny>> {
        let query_string = serde_qs::to_string(&drift_request)
            .map_err(|e| PyVantorError::new_err(e.to_string()))?;

        match drift_request.drift_type {
            DriftType::Spc => {
                let drift = self
                    .rt
                    .block_on(async {
                        let response = self
                            .client
                            .request_with_retry(
                                Routes::SpcDrift,
                                RequestType::Get,
                                None,
                                Some(query_string),
                                None,
                            )
                            .await?;
                        let body = response.bytes().await.unwrap().to_vec();
                        let results: SpcDriftFeatures = serde_json::from_slice(&body)
                            .map_err(|e| VantorError::Error(e.to_string()))?;

                        Ok(results)
                    })
                    .map_err(|e: vantor_error::VantorError| {
                        PyVantorError::new_err(e.to_string())
                    })?;
                Ok(drift.into_bound_py_any(py).unwrap())
            }
            DriftType::Psi => {
                let drift = self
                    .rt
                    .block_on(async {
                        let response = self
                            .client
                            .request_with_retry(
                                Routes::PsiDrift,
                                RequestType::Get,
                                None,
                                Some(query_string),
                                None,
                            )
                            .await?;
                        let body = response.bytes().await.unwrap().to_vec();
                        let results: BinnedPsiFeatureMetrics = serde_json::from_slice(&body)
                            .map_err(|e| VantorError::Error(e.to_string()))?;

                        Ok(results)
                    })
                    .map_err(|e: vantor_error::VantorError| {
                        PyVantorError::new_err(e.to_string())
                    })?;

                Ok(drift.into_bound_py_any(py).unwrap())
            }

            DriftType::Custom => {
                let drift = self
                    .rt
                    .block_on(async {
                        let response = self
                            .client
                            .request_with_retry(
                                Routes::CustomDrift,
                                RequestType::Get,
                                None,
                                Some(query_string),
                                None,
                            )
                            .await?;
                        let body = response.bytes().await.unwrap().to_vec();
                        let results: BinnedCustomMetrics = serde_json::from_slice(&body)
                            .map_err(|e| VantorError::Error(e.to_string()))?;

                        Ok(results)
                    })
                    .map_err(|e: vantor_error::VantorError| {
                        PyVantorError::new_err(e.to_string())
                    })?;

                Ok(drift.into_bound_py_any(py).unwrap())
            }
        }
    }
}
