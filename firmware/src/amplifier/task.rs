use defmt::error;
use embassy_stm32::spi::Word;
use embassy_sync::{blocking_mutex::raw::NoopRawMutex, signal::Signal};

use crate::{
    amplifier::i2s_stereo::{I2SLive, I2SStereo},
    buffer::Buffer,
};

pub async fn run_amplifier_task<'d, const AUD_SIZE: usize, W>(
    audio_buffer: &mut Buffer<i16, AUD_SIZE>,
    stereo: Signal<NoopRawMutex, I2SLive<'d>>,
) where
    W: Word,
{
    loop {
        let audio_chunk = audio_buffer.read_amount::<512>().await;

        if stereo
            .wait()
            .await
            .send_int_frame_chunk::<512>(audio_chunk)
            .await
            .is_err()
        {
            error!("[ERR] I2S unsent");
        };
    }
}
