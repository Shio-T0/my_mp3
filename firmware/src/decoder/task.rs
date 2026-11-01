use crate::buffer::Buffer;

pub async fn run_decoder(storage_buffer: Buffer<u8, _>, audio_buffer: Buffer<i16, _>) {
    let mp3_decoder = Mp3Decoder::new();
    let audio_bits = storage_buffer.load_chunk::<8192>().await;
    let samples = mp3_decoder.get_samples_from_chunk(audio_bits);

    audio_buffer.store_chunk(samples).await;
}
