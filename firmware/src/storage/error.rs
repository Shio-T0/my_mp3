pub enum StorageError {
    FileDoesNotExist,
    CorruptedFile,
    TransactionError,
}
impl embedded_io::Error for StorageError {
    fn kind(&self) -> embedded_io::ErrorKind {
        match *self {
            Self::FileDoesNotExist => embedded_io::ErrorKind::NotFound,
            Self::CorruptedFile => embedded_io::ErrorKind::InvalidData,
            Self::TransactionError => embedded_io::ErrorKind::BrokenPipe,
        }
    }
}
