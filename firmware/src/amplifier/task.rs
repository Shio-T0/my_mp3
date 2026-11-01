use crate::{amplifier::i2s_stereo::I2SStereo, buffer::Buffer};

pub async fn run_amplifier_task(audio_buffer: Buffer<i16, _>) {
    let stereo: I2SStereo<u16, 2048> = I2SStereo::new();

    loop {
        let audio_chunk = audio_buffer.load_chunk::<2048>().await;

        stereo.set_frames(&audio_chunk);

        stereo.send_frames().await?;
    }
}
