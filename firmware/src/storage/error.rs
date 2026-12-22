use thiserror::Error;

use crate::storage::io::error::SdError;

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
    #[error("IO Handling Error")]
    SdError(SdError),
    #[error("Ended File")]
    FileEnded,
    #[error("Index Supplied is out of Bounds")]
    IndexOutOfBounds,
}
