use crate::profiler::types::ConvertedArray;
use num_traits::Float;
use numpy::PyArray2;
use numpy::PyArrayMethods;
use numpy::PyReadonlyArray2;
use pyo3::{prelude::*, types::PyString};
use vantor_error::VantorError;

pub trait DataConverter {
    fn check_for_non_numeric(
        data: &Bound<'_, PyAny>,
    ) -> Result<(Vec<String>, Vec<String>), VantorError>;

    fn process_numeric_features<'py>(
        data: &Bound<'py, PyAny>,
        features: &[String],
    ) -> Result<(Option<Bound<'py, PyAny>>, Option<String>), VantorError>;

    fn process_string_features<'py>(
        data: &Bound<'py, PyAny>,
        features: &[String],
    ) -> Result<Option<Vec<Vec<String>>>, VantorError>;

    fn convert_array_type<'py, F>(
        data: &Bound<'py, PyAny>,
    ) -> Result<PyReadonlyArray2<'py, F>, VantorError>
    where
        F: Float + numpy::Element,
    {
        let dtype = data
            .getattr("dtype")?
            .downcast::<PyString>()
            .map_err(|_| VantorError::Error("Failed to downcast dtype".to_string()))?
            .to_string_lossy()
            .to_string();

        let array = if dtype.contains("int") {
            data.call_method1("astype", ("float64",))?
        } else {
            data.clone()
        };

        let array = array
            .downcast_into::<PyArray2<F>>()
            .map_err(|e| VantorError::Error(e.to_string()))?;

        Ok(array.readonly())
    }

    fn prepare_data<'py>(data: &Bound<'py, PyAny>) -> Result<ConvertedArray<'py>, VantorError>;
}
