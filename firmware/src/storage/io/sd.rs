use embassy_stm32::{
    mode::Async,
    spi::{Error, Spi, mode::Master},
};
use hadris_fat::r#async::{Read, read::FileReader};
use hadris_storage::r#async::BlockDevice;

use crate::storage::io::{
    device::{FatDevice, SdBlockDevice},
    file::File,
    structure::{Structure, Tree},
};

pub struct SdCard<'d> {
    file_structure: Tree<'d>,
    current_playlist_id: Option<u16>,
    current_file_id: Option<u16>,
    device: DeviceReader<'d>,
}

impl<'d> SdCard<'d> {
    /// Creates a new SdCard
    pub fn new(spi: Spi<'d, Async, Master>) -> Self {
        // TODO: Load file structure from SD card into a Structure
        let file_structure = Tree::init(FatDevice::init(SdBlockDevice::init(spi)));
        Self {
            file_structure: file_structure,
            current_playlist: None,
            current_file: None,
            device: DeviceReader { spi },
        }
    }
    pub fn set_current_file(&mut self, track_id: u16) {}
    /// Reads next `SIZE` bytes
    ///
    /// Returns
    ///
    /// The array of read bytes
    pub fn read_next<const SIZE: usize>(&mut self) -> [u8; SIZE] {
        let buf = [0u8; SIZE];
        // TODO: Load next file bytes
        buf
    }
    // Pick the next file on the current playlist
    // the current playlist restarts itself if there is no more files in front of it by using % on
    // the id
    fn next_file(&mut self) {
        self.current_file_id = self
            .file_structure
            .get_playlist(match self.current_playlist_id {
                Some(id) => id,
                None => 0,
            })
            .next_file(self.current_file_id);
    }
}
