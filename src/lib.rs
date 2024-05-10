mod logging;
pub mod math;
mod vantor;
mod types;
use pyo3::prelude::*;
use vantor::_vantor::RustVantor;

#[pymodule]
fn _vantor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RustVantor>()?;
    Ok(())
}
