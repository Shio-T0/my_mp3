use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, watch::Watch};

use crate::playback::playback_command::PlaybackCommand;

pub static COMMAND_WATCHER: Watch<CriticalSectionRawMutex, PlaybackCommand, 3> = Watch::new();
