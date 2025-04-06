use async_trait::async_trait;
use vantor_error::VantorError;
use vantor_settings::ObjectStorageSettings;
use vantor_types::ServerRecords;
use std::path::Path;

#[async_trait]
pub trait ParquetFrame {
    fn new(storage_settings: &ObjectStorageSettings) -> Result<Self, VantorError>
    where
        Self: Sized;

    async fn write_parquet(&self, rpath: &Path, records: ServerRecords)
        -> Result<(), VantorError>;
}
