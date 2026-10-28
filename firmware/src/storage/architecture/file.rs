use crate::storage::error::StorageError;

pub struct File {
    path: &str,
}

impl File {
    pub fn get(path: &str) -> Result<Self, StorageError> {
        // TODO: See if file exists
        Ok(Self { path })
    }
    pub fn see_path(&self) -> &str {
        self.path
    }
}
