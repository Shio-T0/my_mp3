use core::convert::Infallible;

use embedded_hal_bus::spi::DeviceError;
use sdmmc_async::{Error as SdmmcError, SpiError};
use thiserror::Error;

type StmDeviceError = DeviceError<embassy_stm32::spi::Error, Infallible>;

type SdSpiError = SpiError<StmDeviceError>;
type BlockError = SdmmcError<StmDeviceError>;
type VolumeError = SdmmcError<SdSpiError>;

#[derive(Debug, Error)]
pub enum SdError {
    #[error("SpiDeviceError")]
    Spi(SdSpiError),
    #[error("BlockError")]
    Block(BlockError),
    #[error("VolumeError")]
    Volume(VolumeError),
}

impl From<SdSpiError> for SdError {
    fn from(value: SdSpiError) -> Self {
        Self::Spi(value)
    }
}
impl From<BlockError> for SdError {
    fn from(value: BlockError) -> Self {
        Self::Block(value)
    }
}
impl From<VolumeError> for SdError {
    fn from(value: VolumeError) -> Self {
        Self::Volume(value)
    }
}
