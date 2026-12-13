use heapless::String;
use sdmmc_async::{DirEntry, File, Name, Volume};

use crate::storage::Card;

/// # An open Song file
pub struct Song {
    file: File,
    file_info: DirEntry,
}

impl Song {
    /// # Creates a new `Song` file
    ///
    /// `origin_playlist_name` is the name of the playlist where `Song` is contained
    /// `file_info` is a sdmmc_async DirEntry with `is_directory == false`
    /// `device` is the Volume of the SdCard
    ///
    /// # Uses
    ///
    /// This is used within `Playlist` creation (Playlist::new(...))
    pub async fn new<'d>(
        origin_playlist_name: Name,
        file_info: DirEntry,
        device: &Volume<Card<'d>>,
    ) -> Result<Self, ()> {
        let mut path: String<256> = String::new();
        write!(
            &mut path,
            "{}/{}",
            origin_playlist_name.as_str(),
            file_info.name
        );

        let file = device.open_file(&path).await?;
        Ok(Self { file, file_info })
    }
}

/// # The `Playlist` holding its songs
///
/// Has a limited `CAPACITY` for the amount of songs
pub struct Playlist<const CAPACITY: usize> {
    songs: [(Option<Name>, Option<Song>); CAPACITY],
    playlist_info: DirEntry,
}
impl<const CAPACITY: usize> Playlist<CAPACITY> {
    /// # Creates a new `Playlist`
    ///
    /// `playlist_info` is a sdmmc_async DirEntry with `is_directory == true`
    /// `device` is the Volume of the SdCard
    ///
    /// # Uses
    ///
    /// This is used within `Tree` creation (Tree::new(...))
    pub async fn new<'d>(playlist_info: DirEntry, device: &Volume<Card<'d>>) -> Result<Self, ()> {
        let dir = device.open_dir(playlist_info.name.as_str()).await?;
        let mut songs = [(Option::None::<Name>, Option::None::<Song>); CAPACITY];
        let mut songs_count = 0u16;
        loop {
            let listed_file = device.next_entry(&mut dir).await?;
            if listed_file.is_none() {
                break;
            }
            if !listed_file.unwrap().is_directory {
                songs[songs_count] = (
                    Some(listed_file.unwrap().name),
                    Song::new(playlist_info.name, listed_file.unwrap(), device).await?,
                );
                songs_count += 1;
            }
        }
        // TODO: Get files
        Ok(Self {
            songs,
            playlist_info,
        })
    }
}

/// # The mp3 specific abstraction for the SdCard file tree
///
/// Has a `PLAYLIST_MAX` limit on the amount of the Playlists
/// Has a `SONG_MAX` limit that corresponds to each Playlist `CAPACITY`
pub struct Tree<const PLAYLIST_MAX: usize, const SONG_MAX: usize> {
    playlists: [(Option<Name>, Option<Playlist<SONG_MAX>>); PLAYLIST_MAX],
}
impl<const PLAYLIST_MAX: usize, const SONG_MAX: usize> Tree<PLAYLIST_MAX, SONG_MAX> {
    /// # Initiate the file tree
    ///
    /// `device` is the Volume of the SdCard
    ///
    /// Creates all `Playlist`s and `Song`s on the SdCard
    ///
    /// # Limitations
    ///
    /// For this early implementation, it only takes into account folders on the root dir and songs
    /// inside these folders. The rest is ignored
    pub async fn init<'d>(device: &Volume<Card<'d>>) -> Result<Self, ()> {
        // NOTE: For this early implementation, there will only be folders on the root dir
        let root = device.open_root();

        let mut playlists = [(Option::None::<Name>, Option::None::<Playlist>); PLAYLIST_MAX];
        let mut playlist_count = 0u16;
        loop {
            let listed_dir = device.next_entry(&mut root).await?;
            if listed_dir.is_none() {
                break;
            }
            if listed_dir.unwrap().is_directory {
                playlists[playlist_count] = (
                    Some(listed_dir.unwrap().name),
                    Playlist::new(listed_dir.unwrap(), device),
                );
                playlist_count += 1;
            }
        }
        Ok(Self { playlists })
    }
    /// # Get a `Playlist` by its name
    ///
    /// `playlist_name` is an sdmmc_async `Name`
    pub fn get_playlist(&self, playlist_name: Name) -> Option<Playlist<SONG_MAX>> {
        for (name, playlist) in self.playlists {
            if name.is_none() {
                break;
            }
            if playlist_name == name.unwrap() {
                return playlist;
            }
        }
        None
    }
}
