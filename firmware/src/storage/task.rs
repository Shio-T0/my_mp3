use crate::{buffer::Buffer, global::COMMAND_WATCHER, playback::playback_command::PlaybackCommand};

#[embassy_executor::task]
pub async fn run_storage_task(storage_buffer: &'static mut Buffer<u8, 16384>) {
    let command = COMMAND_WATCHER.receiver().unwrap();

    loop {
        match command.get().await {
            PlaybackCommand::Play { track_id } => {
                // TODO: Set the current playing track as the file to read
                sd_card.set_current_file(track_id);
            }
            PlaybackCommand::Resume => continue,
            _ => {
                command.changed().await;
            } // TODO: Implement Seek (this one might be difficult)
        }
        loop {
            // TODO: Implement Reading from SD into buffer
            let items = sd_card.load_from::<1024>(track_id).await;
            storage_buffer.store_slice(items);

            if command.try_changed().is_some() {
                break;
            }
        }
    }
}
