use defmt::error;
use embassy_stm32::spi::Word;

use crate::{amplifier::i2s_stereo::I2SStereo, buffer::Buffer};

pub async fn run_amplifier_task<'d, const AUD_SIZE: usize, W>(
    audio_buffer: &mut Buffer<i16, AUD_SIZE>,
    stereo: &mut I2SStereo<'d>,
) where
    W: Word,
{
    loop {
        let audio_chunk = audio_buffer.load_chunk::<512>().await;

        if stereo
            .send_int_frame_chunk::<512>(audio_chunk)
            .await
            .is_err()
        {
            error!("[ERR] I2S unsent");
        };
    }
}
