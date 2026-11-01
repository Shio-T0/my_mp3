use crate::decoder::music_decoder::{MusicDecoder, Sound};

pub struct Mp3Decoder {
    decoder: Decoder,
}

impl Mp3Decoder {
    pub fn new(source: &[u8]) -> Self {
        Self {
            decoder: Decoder::new(source),
        }
    }
}

impl MusicDecoder for Mp3 {
    fn get_next_sample(&self) -> Result<Sound, ()> {
        if let Some(frame) = self.decoder.next()
            && let Frame::Audio(audio) = frame
        {
            return Ok(Sound::new(audio.sample_rate(), audio.samples()));
        }
        Err(())
    }
}
