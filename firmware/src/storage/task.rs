use embassy_futures::select::{Either, select};

use crate::{buffer::Buffer, global::COMMAND_WATCHER, playback::playback_command::PlaybackCommand};

#[embassy_executor::task]
pub async fn run_storage_task(storage_buffer: &'static mut Buffer<u8, 16384>) {
    let command = COMMAND_WATCHER.receiver().unwrap();

    let current_command = command.get().await;
    loop {
        match current_command {
            PlaybackCommand::Play { track_id } => {
                // TODO: Set the current playing track as the file to read
                sd_card.set_current_file(track_id);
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
            match select(sd_card.load_from::<1024>(), command.changed()).await {
                Either::First(items) => storage_buffer.store_slice(items),
                Either::Second(command) => {
                    current_command = command;
                    break;
                }
            };
        }
    }
}
