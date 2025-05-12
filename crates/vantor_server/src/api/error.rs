use thiserror::Error;

#[derive(Error, Debug)]
pub enum ServerError {
    #[error(transparent)]
    SqlxError(#[from] sqlx::Error),

    #[error(transparent)]
    SqlError(#[from] vantor_sql::sql::error::SqlError),

    #[error(transparent)]
    DataFrameError(#[from] vantor_dataframe::error::DataFrameError),

    #[error("Failed to get entities to archive")]
    GetEntitiesToArchiveError(#[source] vantor_sql::sql::error::SqlError),

    #[error("Failed to get data to archive")]
    GetDataToArchiveError(#[source] vantor_sql::sql::error::SqlError),

    #[error("Failed to update data to archived")]
    UpdateDataToArchivedError(#[source] vantor_sql::sql::error::SqlError),

    #[error("No Profile found")]
    NoProfileFoundError,

    #[error(transparent)]
    DriftError(#[from] vantor_drift::error::DriftError),

    #[error(transparent)]
    RecordError(#[from] vantor_types::error::RecordError),
}
