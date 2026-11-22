use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, watch::Watch};

use crate::playback::playback_command::PlaybackCommand;

// TODO: Make EVENTS -> to broadcast a queue of commands
pub static COMMAND_WATCHER: Watch<CriticalSectionRawMutex, PlaybackCommand, 3> = Watch::new();
