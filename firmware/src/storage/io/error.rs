use core::{convert::Infallible, error::Error as CoreError};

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
    Spi(#[from] SdSpiError),
    #[error("BlockError")]
    Block(#[from] BlockError),
    #[error("VolumeError")]
    Volume(#[from] VolumeError),
}
trait FooError: CoreError {}
impl FooError for VolumeError {}
