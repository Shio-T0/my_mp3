use embassy_stm32::{i2s, time::Hertz};

use crate::buffer::Chunk;

pub struct I2SStereo {
    config: i2s::Config,
}

impl I2SStereo {
    pub fn new() -> Self {
        let mut config = embassy_stm32::i2s::Config::default();
        config.master_clock = false;
        Self { config }
    }
    pub fn send_int_frame_chunk(&self, chunk: Chunk<i16, 2048>) {
        // TODO: Send chunk over I2S
    }
    pub fn reconfigure_frequency(&mut self, frequency: Hertz) {
        self.config.frequency = frequency;
    }
}
