use crate::storage::{architecture::file::File, cards::card::Card};

pub struct Playlist<const N: u16> {
    musics: [File; N],
}

impl Playlist {
    pub fn init(card: impl Card, folder_path: &str) {
        card.iter_dir().map(|&path| )
    }

}
