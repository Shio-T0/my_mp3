use thiserror::Error;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Set Playlist Not Found")]
    PlaylistNotFound,
    #[error("Set File Not Found")]
    FileNotFound,
    #[error("File Not yet Set")]
    FileNotSet,
    #[error("Playlist is Empty")]
    EmptyPlaylist,
    #[error("Playlist Not yet Set")]
    PlaylistNotSet,
}
