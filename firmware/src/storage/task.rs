use defmt::error;
use embassy_futures::select::{Either, select};
use embassy_stm32::{
    gpio::Output,
    mode::Async,
    spi::{Spi, mode::Master},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, watch::Receiver};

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
    let mut command_receiver = COMMAND_WATCHER.receiver().unwrap();
    let mut sd_card = match SdCard::new(spi, cs).await {
        Ok(card) => card,
        Err(e) => {
            error!("Inicialize Err: {}", defmt::Display2Format(&e));
            return;
        }
    };

    let current_command = command_receiver.get().await;

    match exec_command(
        &mut sd_card,
        current_command,
        &mut command_receiver,
        storage_buffer,
    )
    .await
    {
        Ok(_) => (),
        Err(err) => error!("Exec Err: {}", defmt::Display2Format(&err)),
    }
}
async fn exec_command<'d>(
    sd_card: &mut SdCard<'d>,
    mut current_command: PlaybackCommand,
    command_receiver: &mut Receiver<'d, CriticalSectionRawMutex, PlaybackCommand, 3>,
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
                current_command = command_receiver.changed().await;
                continue;
            } // TODO: Implement Seek (this one might be difficult)
              // PlaybackCommand::Seek { position } => todo!(),
        }
        loop {
            match select(sd_card.read_next::<1024>(), command_receiver.changed()).await {
                // TODO: Implement Reading from SD into buffer
                Either::First(items) => {
                    let items = items?;
                    storage_buffer.store_slice(&items);
                }
                Either::Second(command) => {
                    current_command = command;
                    break;
                }
            };
        }
    }
}
