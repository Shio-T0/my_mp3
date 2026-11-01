use mbop3::{Decoder, MAX_SAMPLES_PER_FRAME};

use crate::buffer::Buffer;

// WARN: The amout of mp3 input (from buffer) needed to get one pcm, is variable.
// TODO: Use FrameInfo.frame_bytes to keep the bytes consumed tracked (0 means it needs more bytes)

pub async fn run_decoder(storage_buffer: Buffer<u8, _>, audio_buffer: Buffer<i16, _>) {
    let decoder = Decoder::new();

    let mp3_chunk = storage_buffer.load_chunk::<4096>().await;
    loop {
        let mut pcm = [0i16; MAX_SAMPLES_PER_FRAME];
        let (samples, info) = decoder.decode_frame(mp3_chunk.items(), pcm);
        if info.frame_bytes == 0 {
            mp3_chunk.reload();
            continue;
        }
        mp3_chunk.drain(info.frame_bytes);

        audio_buffer.store_chunk(Chunk::from(pcm));
    }
}
