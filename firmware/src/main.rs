#![no_std]
#![no_main]

mod fmt;

use my_mp3::{amplifier::i2s_stereo::I2SStereo, buffer::Buffer};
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
    time::Hertz,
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

    let mut storage_buffer: Buffer<u8, 16384> = Buffer::new();
    let mut audio_buffer: Buffer<i16, 4098> = Buffer::new();

    let mut stereo: I2SStereo = I2SStereo::new();

    loop {
        button.wait_for_high().await;
        led.set_high();
        button.wait_for_low().await;
        led.set_low();
    }
}
