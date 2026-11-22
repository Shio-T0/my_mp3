#[derive(Clone)]
pub enum PlaybackCommand {
    Play { track_id: u16 },
    Pause,
    Resume,
    // Seek { position: usize },
}
