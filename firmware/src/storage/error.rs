use sdmmc_async::SpiError;
use thiserror::Error;

#[derive(Error)]
pub enum StorageError {
    #[error("spi error {0}")]
    Spi(#[from] SpiError),
}
