#[derive(Clone)]
pub struct Path {
    pub playlist_index: u16,
    pub file_index: u16,
}
impl Path {
    pub fn new(playlist_index: u16, file_index: u16) -> Self {
        Self {
            playlist_index,
            file_index,
        }
    }
}
