use crate::path::Path;

#[derive(Clone)]
pub enum PlaybackCommand {
    Play(Path),
    Pause,
    Resume,
    // Seek { position: usize },
}
