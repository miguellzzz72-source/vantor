use pyo3::prelude::*;
use vantor_client::*;

#[pymodule]
pub fn types(m: &Bound<'_, PyModule>) -> PyResult<()> {
    
    m.add_class::<DriftType>()?;
    m.add_class::<RecordType>()?;
    m.add_class::<CommonCrons>()?;
    m.add_class::<DataType>()?;
    m.add("VantorError", m.py().get_type::<PyVantorError>())?;

    Ok(())
}