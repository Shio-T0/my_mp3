use sdmmc_async::Name;

#[derive(Clone)]
pub struct Path {
    pub playlist_name: Name,
    pub file_name: Name,
}
