use crate::storage::io::{device::FatDevice, file::File};

pub struct Playlist<'p> {
    files: &'p [(u16, File)],
}

pub struct Tree<'s> {
    playlists: &'s [(u16, Playlist<'s>)],
}
impl<'s> Tree<'s> {
    pub fn init(device: &FatDevice) -> Self {
        
        Self { playlists: // TODO:: create playlists }

        
    }
    pub fn get_playlist(&self, playlist_id: u16) -> Option<&Playlist<'s>> {
        for (id, playlist) in self.playlists {
            if *id == playlist_id {
                return Some(playlist);
            }
        }
        None
    }
}
