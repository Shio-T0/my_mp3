use core::convert::Infallible;

use embedded_hal_bus::spi::DeviceError;
use sdmmc_async::{Error, SpiError};
use thiserror::Error;

type StmDeviceError = DeviceError<embassy_stm32::spi::Error, Infallible>;

type SdSpiError = SpiError<StmDeviceError>;
type BlockError = Error<StmDeviceError>;
type VolumeError = Error<SdSpiError>;

#[derive(Debug, Error)]
pub enum SdError {
    #[error("SpiDeviceError")]
    Spi(#[from] SdSpiError),
    #[error("BlockError")]
    Block(#[from] BlockError),
    #[error("VolumeError")]
    Volume(#[from] VolumeError),
}
