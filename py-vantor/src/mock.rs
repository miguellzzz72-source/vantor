use pyo3::prelude::*;
use vantor_client::MockConfig;
use vantor_mocks::{OpenAITestServer, VantorTestServer};

#[pymodule]
pub fn mock(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<VantorTestServer>()?;
    m.add_class::<OpenAITestServer>()?;
    m.add_class::<MockConfig>()?;

    Ok(())
}
