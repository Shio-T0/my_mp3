use core::todo;

use crate::storage::cards::card::Card;

/// Abstraction over the SPI
///
/// Holds all comunication to the Sd card through SPI
pub struct SdCard {}

impl Card for SdCard {
    fn load_file(file_path: &str) -> Self {
        Self
    }
    fn iter_dir(&self, dir: &str) -> core::option::Iter<&str> {
        // TODO: Make an iterator over the files in a directory
        todo!()
    }
}
