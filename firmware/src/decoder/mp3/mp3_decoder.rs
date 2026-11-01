use mbop3::Decoder;

use crate::decoder::music_decoder::{MusicDecoder, Sound};

pub struct Mp3Decoder {
    decoder: Decoder,
}

impl Mp3Decoder {
    pub fn new(source: &[u8]) -> Self {
        Self {
            decoder: Decoder::new(),
        }
    }
}

impl MusicDecoder for Mp3 {}
