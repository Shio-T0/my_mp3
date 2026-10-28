#![no_std]
#![no_main]

mod fmt;

#[cfg(not(feature = "defmt"))]
use panic_halt as _;
#[cfg(feature = "defmt")]
use {defmt_rtt as _, panic_probe as _};

use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts,
    exti::ExtiInput,
    gpio::{Level, Output, Speed},
    interrupt::typelevel,
};
use embassy_sync::signal::Signal;
use fmt::info;

bind_interrupts!(struct Irqs {
    EXTI15_10 => embassy_stm32::exti::InterruptHandler<typelevel::EXTI15_10>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    let mut led = Output::new(p.PA5, Level::High, Speed::Medium);

    let mut button = ExtiInput::new(p.PC13, p.EXTI13, embassy_stm32::gpio::Pull::Down, Irqs);

    loop {
        button.wait_for_high().await;
        led.set_high();
        button.wait_for_low().await;
        led.set_low();
    }
}
#[embassy_executor::task]
async fn read_storage(buf: &mut [u8]) {}

#[embassy_executor::task]
async fn read_decoder(buf: &mut [u8]) {}
