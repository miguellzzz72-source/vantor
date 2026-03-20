use pyo3::prelude::*;
use vantor_client::DatasetClient;

pub fn add_dataset_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<DatasetClient>()?;
    Ok(())
}
