mod logging;
mod math;
mod vantor;
mod types;
use pyo3::prelude::*;
use vantor::_vantor::Vantor;

/// Python implementation for the Rusty Logger
#[pymodule]
fn _vantor(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<Vantor>()?;
    Ok(())
}
