use crate::{amplifier::i2s_stereo::I2SStereo, buffer::Buffer};

pub async fn run_amplifier_task<T, const AUD_SIZE: usize>(
    audio_buffer: Buffer<i16, AUD_SIZE>,
    stereo: I2SStereo,
) {
    loop {
        let audio_chunk = audio_buffer.load_chunk::<2048>().await;

        stereo.send_int_frame_chunk(audio_chunk).await;
    }
}
