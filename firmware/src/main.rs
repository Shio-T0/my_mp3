#![no_std]
#![no_main]

mod fmt;

use my_mp3::{
    amplifier::{i2s_stereo::I2SStereo, task::run_amplifier_task},
    buffer::Buffer,
    decoder::task::run_decoder_task,
    irqs::Irqs,
    playback::playback_command::PlaybackCommand,
    storage::task::run_storage_task,
};
#[cfg(not(feature = "defmt"))]
use panic_halt as _;
#[cfg(feature = "defmt")]
use {defmt_rtt as _, panic_probe as _};

use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts,
    exti::ExtiInput,
    gpio::{Level, Output, Speed},
    i2s,
    interrupt::typelevel,
    time::Hertz,
};
use embassy_sync::{
    blocking_mutex::raw::{CriticalSectionRawMutex, NoopRawMutex},
    signal::Signal,
};
use fmt::info;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    let mut led = Output::new(p.PA5, Level::High, Speed::Medium);

    let mut button = ExtiInput::new(p.PC13, p.EXTI13, embassy_stm32::gpio::Pull::Down, Irqs);

    let mut storage_buffer: Buffer<u8, 16384> = Buffer::new(2048);
    let mut audio_buffer: Buffer<i16, 4096> = Buffer::new(512);

    let mut txdma_buf = [0u16; 512];

    // Spawn main tasks
    spawner.spawn(run_storage_task(&mut storage_buffer).unwrap());

    let frequency_signal = Signal::new();
    spawner
        .spawn(run_decoder_task(&mut storage_buffer, &mut audio_buffer, frequency_signal).unwrap());

    spawner.spawn(run_amplifier_task(&mut audio_buffer, frequency_signal).unwrap());

    loop {
        // TODO: Stop, Play, Resume, Seek implementation for the button-driven control using Watch
    }
}
