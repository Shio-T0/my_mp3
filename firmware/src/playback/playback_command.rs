#[derive(Clone)]
pub enum PlaybackCommand {
    Play { track_id: u16 },
    Stop,
    Resume,
    Seek { position: usize },
}
