pub trait MusicDecoder<S> {
    fn get_pcm(&self, audio_chunk: [u8; ]) -> [i16; mbop3::MAX_SAMPLES_PER_FRAME];
}

pub struct Sound {
    sample_rate: u32,
    samples: &[i16],
}
impl Sound {
    pub fn new(sample_rate: u32, samples: &[i16]) -> Self {
        Self {
            sample_rate,
            samples,
        }
    }
}
