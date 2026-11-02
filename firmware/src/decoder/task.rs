use mbop3::{Decoder, MAX_SAMPLES_PER_FRAME};

use crate::buffer::{Buffer, Chunk};

pub async fn run_decoder<const STR_SIZE: usize, const AUD_SIZE: usize>(
    storage_buffer: &mut Buffer<u8, STR_SIZE>,
    audio_buffer: &mut Buffer<i16, AUD_SIZE>,
) {
    let mut decoder = Decoder::new();

    let mut mp3_chunk = storage_buffer.load_chunk::<4096>().await;
    loop {
        let mut pcm = [0i16; MAX_SAMPLES_PER_FRAME];
        let (samples, info) = decoder.decode_frame(mp3_chunk.items_ref(), Some(&mut pcm));

        // Refill chunk if the current byte amount less than a frame
        if info.frame_bytes == 0 {
            mp3_chunk.refill_from::<STR_SIZE>(storage_buffer).await;
            continue;
        }

        // Remove the bytes decoded into the pcm to read new next time
        mp3_chunk.drain_front(info.frame_bytes as usize);

        // Send the pcm to the audio buffer
        audio_buffer.store_chunk(Chunk::from(pcm));
    }
}
