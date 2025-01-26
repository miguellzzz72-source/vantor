use crate::queue::psi::PsiQueue;
use crate::queue::spc::SpcQueue;
use pyo3::prelude::*;
use vantor_error::{PyVantorError, VantorError};
use vantor_types::psi::PsiDriftProfile;
use vantor_types::spc::SpcDriftProfile;
use vantor_types::DriftType;
use vantor_types::Features;
use tracing::debug;
use tracing::info;

pub enum Queue {
    Spc(SpcQueue),
    Psi(PsiQueue),
}

impl Queue {
    pub fn new(
        drift_profile: &Bound<'_, PyAny>,
        config: &Bound<'_, PyAny>,
    ) -> Result<Self, VantorError> {
        let drift_type = drift_profile
            .getattr("config")?
            .getattr("drift_type")?
            .extract::<DriftType>()?;

        match drift_type {
            DriftType::Spc => {
                let drift_profile = drift_profile.extract::<SpcDriftProfile>()?;
                Ok(Queue::Spc(SpcQueue::new(drift_profile, config)?))
            }
            DriftType::Psi => {
                let drift_profile = drift_profile.extract::<PsiDriftProfile>()?;
                Ok(Queue::Psi(PsiQueue::new(drift_profile, config)?))
            }
            _ => Err(VantorError::Error("Invalid drift type".to_string())),
        }
    }

    pub fn insert(&mut self, features: Features) -> Result<(), VantorError> {
        match self {
            Queue::Spc(queue) => queue.insert(features),
            Queue::Psi(queue) => queue.insert(features),
        }
    }

    pub fn flush(&mut self) -> Result<(), VantorError> {
        match self {
            Queue::Spc(queue) => queue.flush(),
            Queue::Psi(queue) => queue.flush(),
        }
    }
}

#[pyclass]
pub struct VantorQueue {
    queue: Queue,
}

#[pymethods]
impl VantorQueue {
    #[new]
    #[pyo3(signature = (drift_profile, config))]
    pub fn new(
        drift_profile: &Bound<'_, PyAny>,
        config: &Bound<'_, PyAny>,
    ) -> Result<Self, VantorError> {
        info!("Starting VantorQueue");
        Ok(VantorQueue {
            queue: Queue::new(drift_profile, config)?,
        })
    }

    pub fn insert(&mut self, features: Features) -> PyResult<()> {
        debug!("Inserting features into queue: {:?}", features);
        self.queue
            .insert(features)
            .map_err(|e| PyVantorError::new_err(e.to_string()))?;
        debug!("Inserted features into queue");
        Ok(())
    }

    pub fn flush(&mut self) -> PyResult<()> {
        debug!("Flushing queue");
        match &mut self.queue {
            Queue::Spc(queue) => queue
                .flush()
                .map_err(|e| PyVantorError::new_err(e.to_string())),
            Queue::Psi(queue) => queue
                .flush()
                .map_err(|e| PyVantorError::new_err(e.to_string())),
        }
    }
}
