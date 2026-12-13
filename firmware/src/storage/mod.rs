use embassy_stm32::{
    gpio::Output,
    mode::Async,
    spi::{Spi, mode::Master},
};
use embassy_time::Delay;
use embedded_hal_bus::spi::ExclusiveDevice;
use sdmmc_async::SpiSdCard;

mod architecture;
mod error;
mod io;
pub mod task;

pub type Bus<'d> = Spi<'d, Async, Master>;
pub type Device<'d> = ExclusiveDevice<Bus<'d>, Output<'d>, Delay>;
pub type Card<'d> = SpiSdCard<Device<'d>, Delay>;
