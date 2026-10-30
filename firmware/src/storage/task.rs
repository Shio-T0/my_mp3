use core::todo;
use embassy_sync::signal::Signal;

use crate::{
    buffer::{Buffer, BufferState},
    decoder::mp3::mp3_decoder::Mp3,
    sdcard::commands::StorageCommand,
};

async fn run_storage_task(
    storage_buffer: Buffer,
    storage_command: Signal<_, StorageCommand>,
    buffer_state: Signal<_, BufferState>,
) {
    loop {
        if let StorageCommand::Play(file_name) = storage_command.wait().await
            && buffer_state.wait().await == BufferState::Free
        {
            buffer_state.signal(BufferState::Busy);
            // TODO: load the buffer with file's contents.

            buffer_state.signal(BufferState::Free);
        }

        // TODO: await for buffer use.
        // TODO: stop if buffer full and wait till emptied.
    }
}
