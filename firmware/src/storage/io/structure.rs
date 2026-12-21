use core::fmt::Write;
use heapless::String;
use sdmmc_async::{DirEntry, File, Name, Volume};

use crate::{
    path::Path,
    storage::{Card, error::StorageError, io::error::SdError},
};

/// # An open Song file
#[derive(Clone, Copy)]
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
        device: &mut Volume<Card<'d>>,
    ) -> Result<Self, SdError> {
        let mut path: String<256> = String::new();
        write!(
            &mut path,
            "{}/{}",
            origin_playlist_name.as_str(),
            file_info.name.as_str()
        );

        let file = device.open_file(&path).await?;
        Ok(Self { file, file_info })
    }
    /// Transform a `Song` into a File for I/O operations
    pub fn into_file(&self) -> File {
        self.file
    }
    pub fn get_name(&self) -> Name {
        self.file_info.name
    }
}

/// # The `Playlist` holding its songs
///
/// Has a limited `CAPACITY` for the amount of songs
#[derive(Clone, Copy)]
pub struct Playlist<const CAPACITY: usize> {
    songs: [(Option<Name>, Option<Song>); CAPACITY],
    playlist_info: DirEntry,
    current_song_index: usize,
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
    pub async fn new<'d>(
        playlist_info: DirEntry,
        device: &mut Volume<Card<'d>>,
    ) -> Result<Self, SdError> {
        let mut dir = device.open_dir(playlist_info.name.as_str()).await?;
        let mut songs = [(Option::None::<Name>, Option::None::<Song>); CAPACITY];
        let mut songs_count = 0usize;
        loop {
            let listed_file = device.next_entry(&mut dir).await?;
            if listed_file.is_none() {
                break;
            }
            if !listed_file.unwrap().is_directory {
                songs[songs_count] = (
                    Some(listed_file.unwrap().name),
                    Some(Song::new(playlist_info.name, listed_file.unwrap(), device).await?),
                );
                songs_count += 1;
            }
        }
        // TODO: Get files
        Ok(Self {
            songs,
            playlist_info,
            current_song_index: 0,
        })
    }
    /// Get a `Song` by is File name
    pub fn get_song(&self, file_name: Name) -> Result<Song, StorageError> {
        for (name, song) in self.songs {
            if name.is_none() {
                break;
            }
            if file_name.as_str() == name.unwrap().as_str() {
                return Ok(song.unwrap());
            }
        }
        Err(StorageError::FileNotFound)
    }
    pub fn next_song(&mut self) -> Result<Song, StorageError> {
        self.current_song_index += 1 % CAPACITY;
        if let Some(song) = self.songs[1].1 {
            return Ok(song);
        }
        self.current_song_index = 0;
        match self.songs[0].1 {
            Some(song) => return Ok(song),
            None => return Err(StorageError::EmptyPlaylist),
        }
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
    pub async fn init<'d>(device: &mut Volume<Card<'d>>) -> Result<Self, SdError> {
        // NOTE: For this early implementation, there will only be folders on the root dir
        let mut root = device.open_root();

        let mut playlists =
            [(Option::None::<Name>, Option::None::<Playlist<SONG_MAX>>); PLAYLIST_MAX];
        let mut playlist_count = 0usize;
        loop {
            let listed_dir = device.next_entry(&mut root).await?;
            if listed_dir.is_none() {
                break;
            }
            if listed_dir.unwrap().is_directory {
                playlists[playlist_count] = (
                    Some(listed_dir.unwrap().name),
                    Some(Playlist::new(listed_dir.unwrap(), device).await?),
                );
                playlist_count += 1;
            }
        }
        Ok(Self { playlists })
    }
    /// # Get a `Playlist` by its name
    ///
    /// `playlist_name` is an sdmmc_async `Name`
    fn get_playlist(&self, playlist_name: Name) -> Result<Playlist<SONG_MAX>, StorageError> {
        for (name, playlist) in self.playlists {
            if name.is_none() {
                break;
            }
            if playlist_name.as_str() == name.unwrap().as_str() {
                return Ok(playlist.unwrap());
            }
        }
        Err(StorageError::PlaylistNotFound)
    }
    /// # Get the `Path` to the next file on the current playlist
    ///
    /// Returns Err if the playlist is not set or is empty
    pub fn next_file_in_playlist(&mut self, playlist_name: Name) -> Result<Path, StorageError> {
        let mut playlist = self.get_playlist(playlist_name)?;
        let file_name = playlist.next_song()?.get_name();

        Ok(Path {
            playlist_name,
            file_name,
        })
    }
    /// Get the `Song` from a file path
    ///
    /// Returns Err if there is no such playlist or file (if path does not exist)
    pub fn get_song_from_path(&self, file_path: Path) -> Result<Song, StorageError> {
        let song = self
            .get_playlist(file_path.playlist_name)?
            .get_song(file_path.file_name)?;
        Ok(song)
    }
}
