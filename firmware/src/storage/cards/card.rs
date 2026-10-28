use core::option::Iter;

pub trait Card {
    pub fn load_file(file_path: &str) -> Self;
    pub fn iter_dir(&self) -> Iter<&str>;
}

