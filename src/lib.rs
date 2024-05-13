mod logging;
pub mod math;
mod vantor;
mod types;
use pyo3::prelude::*;
use vantor::_vantor::RustVantor;
use types::_types::{FeatureMonitorProfile, MonitorProfile};

#[pymodule]
fn _vantor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RustVantor>()?;
    m.add_class::<MonitorProfile>()?;
    m.add_class::<FeatureMonitorProfile>()?;
    Ok(())
}
