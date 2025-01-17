use pyo3::prelude::*;
use vantor_client::*;

#[pymodule]
pub fn queue(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<VantorQueue>()?;
    m.add_class::<VantorProducer>()?;
    m.add_class::<KafkaConfig>()?;
    m.add_class::<RabbitMQConfig>()?;
    m.add_class::<HTTPConfig>()?;
    Ok(())
}
