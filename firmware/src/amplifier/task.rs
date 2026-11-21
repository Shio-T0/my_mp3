use defmt::error;
use embassy_stm32::time::Hertz;
use embassy_sync::{blocking_mutex::raw::NoopRawMutex, signal::Signal};

use crate::buffer::Buffer;

#[embassy_executor::task]
pub async fn run_amplifier_task(
    audio_buffer: &'static mut Buffer<i16, 4096>,
    frequency_signal: Signal<NoopRawMutex, Hertz>,
) {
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
