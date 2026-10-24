pub trait MusicDecoder<S> {
    fn get_next_sample(&self) -> Result<Sound, ()>;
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
