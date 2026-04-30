use pyo3::prelude::*;

#[pyclass]
pub struct VantorEnv;

#[pymethods]
impl VantorEnv {
    #[staticmethod]
    pub fn set_offline() {
        std::env::set_var("VANTOR_OFFLINE", "1");
    }

    #[staticmethod]
    pub fn is_offline() -> bool {
        std::env::var("VANTOR_OFFLINE").as_deref() == Ok("1")
    }
}

pub fn add_env_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<VantorEnv>()?;
    Ok(())
}
