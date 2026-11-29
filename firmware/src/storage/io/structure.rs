use crate::storage::io::file::File;

pub struct Playlist<'p> {
    files: &'p [(u16, File)],
}

pub struct Structure<'s> {
    playlists: &'s [(u16, Playlist<'s>)],
}
impl<'s> Structure<'s> {
    pub fn get_playlist(&self, playlist_id: u16) -> Option<&Playlist<'s>> {
        for (id, playlist) in self.playlists {
            if *id == playlist_id {
                return Some(playlist);
            }
        }
        None
    }
}
