use embassy_stm32::time::Hertz;
use embassy_sync::{blocking_mutex::raw::NoopRawMutex, signal::Signal};
use mbop3::{Decoder, MAX_SAMPLES_PER_FRAME};

use crate::{
    amplifier::i2s_stereo::I2SStereo,
    buffer::{Buffer, Chunk},
};

pub async fn run_decoder<const STR_SIZE: usize, const AUD_SIZE: usize, T>(
    storage_buffer: &mut Buffer<u8, STR_SIZE>,
    audio_buffer: &mut Buffer<i16, AUD_SIZE>,
    frequency_signal: Signal<NoopRawMutex, Hertz>,
) {
    let mut decoder = Decoder::new();

    let mut current_frequency: i32 = 0;

    let mut mp3_chunk = storage_buffer.load_chunk::<4096>().await;
    loop {
        let mut pcm = [0i16; MAX_SAMPLES_PER_FRAME];
        let (_samples, info) = decoder.decode_frame(mp3_chunk.items_ref(), Some(&mut pcm));

        // Refill chunk if the current byte amount less than a frame
        if info.frame_bytes == 0 {
            mp3_chunk.refill_from::<STR_SIZE>(storage_buffer).await;
            continue;
        }

        // Send new frequency to reconfigure I2S if needed
        if info.hz != current_frequency {
            current_frequency = info.hz;
            frequency_signal.signal(Hertz::hz(current_frequency as u32));
        }

        // Remove the bytes decoded into the pcm to read new next time
        mp3_chunk.drain_front(info.frame_bytes as usize);

        // Send the pcm to the audio buffer
        audio_buffer.store_chunk(Chunk::from(pcm));
    }
}
