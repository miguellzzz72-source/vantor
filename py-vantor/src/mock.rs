use potato_head::mock::LLMTestServer;
use pyo3::prelude::*;
use vantor_client::MockConfig;
use vantor_mocks::VantorTestServer;

pub fn add_mock_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<VantorTestServer>()?;
    m.add_class::<LLMTestServer>()?;
    m.add_class::<MockConfig>()?;

    Ok(())
}
