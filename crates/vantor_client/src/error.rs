use pyo3::PyErr;
use pyo3::exceptions::PyRuntimeError;
use vantor_drift::error::DriftError;
use vantor_profile::DataProfileError;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DataError {
    #[error("Failed to downcast Python object: {0}")]
    DowncastError(String),

    #[error("Data type not supported: {0}")]
    UnsupportedDataTypeError(String),

    #[error("Data type must be a numpy array")]
    NotNumpyArrayError,

    #[error("Column names must be strings")]
    ColumnNamesMustBeStrings,

    #[error(
        "Detected missing, Nan, or infinite values in the data. Vantor does not currently support these value types"
    )]
    MissingNanOrInfiniteValues,

    #[error("{0}")]
    PyError(String),
}

impl From<DataError> for PyErr {
    fn from(err: DataError) -> PyErr {
        let msg = err.to_string();
        PyRuntimeError::new_err(msg)
    }
}

impl From<PyErr> for DataError {
    fn from(err: PyErr) -> Self {
        DataError::PyError(err.to_string())
    }
}

impl From<DataError> for DriftError {
    fn from(err: DataError) -> Self {
        DriftError::RunTimeError(err.to_string())
    }
}

impl From<DataError> for DataProfileError {
    fn from(err: DataError) -> Self {
        DataProfileError::RuntimeError(err.to_string())
    }
}
