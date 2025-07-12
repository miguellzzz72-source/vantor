use pyo3::prelude::*;
use vantor_client::MockConfig;
use vantor_mocks::VantorTestServer;

#[pymodule]
pub fn mock(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<VantorTestServer>()?;
    m.add_class::<MockConfig>()?;
    // Add classes based on feature flags
    #[cfg(feature = "server")]
    {
        m.add_class::<vantor_mocks::PotatoPyAgent>()?;
        m.add_class::<vantor_mocks::PotatoWorkflow>()?;
        m.add_class::<vantor_mocks::PotatoTask>()?;
        m.add_class::<vantor_mocks::PotatoPrompt>()?;
        m.add_class::<vantor_mocks::PotatoScore>()?;
        m.add_class::<vantor_mocks::PotatoOpenAITestServer>()?;
    }

    #[cfg(not(feature = "server"))]
    {
        m.add_class::<vantor_mocks::MockPyAgent>()?;
        m.add_class::<vantor_mocks::MockWorkflow>()?;
        m.add_class::<vantor_mocks::MockTask>()?;
        m.add_class::<vantor_mocks::MockPrompt>()?;
        m.add_class::<vantor_mocks::MockScore>()?;
        m.add_class::<vantor_mocks::MockOpenAITestServer>()?;
    }

    Ok(())
}
