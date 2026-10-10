use rmp3::{Decoder, Frame, Sample};

use crate::decoder::music_decoder::MusicDecoder;

pub struct Mp3 {
    decoder: Decoder,
}

impl Mp3 {
    pub fn new(source: &[u8]) -> Self {
        Self {
            decoder: Decoder::new(source),
        }
    }
}

impl MusicDecoder for Mp3 {
    fn get_next_sample(&self) -> Result<(u32, &[Sample]), ()> {
        if let Some(frame) = self.decoder.next()
            && let Frame::Audio(audio) = frame
        {
            return Ok((audio.sample_rate(), audio.samples()));
        }
        Err(())
    }
}
