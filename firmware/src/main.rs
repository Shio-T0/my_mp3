#![no_std]
#![no_main]

mod fmt;

use my_mp3::{
    amplifier::{i2s_stereo::I2SStereo, task::run_amplifier_task},
    buffer::Buffer,
    decoder::task::run_decoder_task,
    global::COMMAND_WATCHER,
    irqs::Irqs,
    path::Path,
    playback::playback_command::PlaybackCommand,
    storage::task::run_storage_task,
};
#[cfg(not(feature = "defmt"))]
use panic_halt as _;
use sdmmc_async::Name;
#[cfg(feature = "defmt")]
use {defmt_rtt as _, panic_probe as _};

use embassy_executor::Spawner;
use embassy_stm32::{
    bind_interrupts,
    exti::ExtiInput,
    gpio::{Level, Output, Speed},
    i2s::{self, I2S, Mode},
    interrupt::typelevel,
    spi::{Config, Spi},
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

    // Setup I2S2 for amplifiers ---------
    let mut txdma_buf = [0u16; 4096];

    let mut i2s_config = i2s::Config::default();
    i2s_config.frequency = Hertz(48_000);
    i2s_config.mode = Mode::Master;
    i2s_config.standard = i2s::Standard::Philips;
    i2s_config.format = i2s::Format::Data16Channel16;
    i2s_config.master_clock = false;

    let i2s = I2S::new_txonly_nomck(
        p.SPI2,
        p.PB15,
        p.PB12,
        p.PB13,
        p.DMA1_CH4,
        &mut txdma_buf,
        Irqs,
        i2s_config,
    );
    // -----------------------------------

    // Setup SPI1 for SD card ------------
    let spi = Spi::new(
        p.SPI1,
        p.PA5,
        p.PA6,
        p.PA7,
        p.DMA2_CH3,
        p.DMA2_CH0,
        Irqs,
        Config::default(),
    );
    let cs = Output::new(p.PA4, Level::High, Speed::Medium);
    // -----------------------------------

    // Spawn main tasks ------------------
    spawner.spawn(run_storage_task(&mut storage_buffer, spi, cs).unwrap());

    let frequency_signal = Signal::new();
    spawner
        .spawn(run_decoder_task(&mut storage_buffer, &mut audio_buffer, frequency_signal).unwrap());

    spawner.spawn(run_amplifier_task(&mut audio_buffer, frequency_signal).unwrap());
    // -----------------------------------

    // NOTE: Test:
    let command_sender = COMMAND_WATCHER.sender();

    command_sender.send(PlaybackCommand::Play(Path::new(0, 0)));

    loop {
        // TODO: Stop, Play, Resume, Seek implementation for the button-driven control using Watch
        cortex_m::asm::wfi();
    }
}
