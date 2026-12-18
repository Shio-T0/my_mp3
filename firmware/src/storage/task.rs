use defmt::error;
use embassy_futures::select::{Either, select};
use embassy_stm32::{
    gpio::Output,
    mode::Async,
    spi::{Spi, mode::Master},
};

use crate::{
    buffer::Buffer,
    global::COMMAND_WATCHER,
    playback::playback_command::PlaybackCommand,
    storage::{error::StorageError, io::sd::SdCard},
};

#[embassy_executor::task]
pub async fn run_storage_task(
    storage_buffer: &'static mut Buffer<u8, 16384>,
    spi: Spi<'static, Async, Master>,
    cs: Output<'static>,
) {
    let mut command = COMMAND_WATCHER.receiver().unwrap();
    let sd_card = match SdCard::new(spi, cs).await {
        Ok(card) => card,
        Err(e) => {
            error!("Inicialize Err: {}", defmt::Display2Format(&e));
            return;
        }
    };

    let current_command = command.get().await;

    match exec_command(sd_card, current_command, storage_buffer).await {
        Ok(_) => (),
        Err(err) => error!("Exec Err: {}", defmt::Display2Format(&err)),
    }
}
async fn exec_command<'d>(
    sd_card: SdCard<'d>,
    current_command: PlaybackCommand,
    storage_buffer: &'static mut Buffer<u8, 16384>,
) -> Result<(), StorageError> {
    loop {
        match current_command {
            PlaybackCommand::Play(track_path) => {
                // Set the current playing track as the file to read
                sd_card.set_current_file(track_path)?;
            }
            PlaybackCommand::Resume => (),
            PlaybackCommand::Pause => {
                current_command = command.changed().await;
                continue;
            } // TODO: Implement Seek (this one might be difficult)
              // PlaybackCommand::Seek { position } => todo!(),
        }
        loop {
            // TODO: Implement Reading from SD into buffer
            match select(sd_card.read_next::<1024>()?, command.changed()).await {
                Either::First(items) => storage_buffer.store_slice(&items),
                Either::Second(command) => {
                    current_command = command;
                    break;
                }
            };
        }
    }
}
