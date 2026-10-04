use core::todo;

use rmp3::{Audio, Decoder, Frame};

enum Mp3State {
    Ready,
    Playing,
    Paused,
}

#[derive(Default)]
pub struct Mp3 {
    audio: &[Audio],
    state: Mp3State,
}

impl Mp3 {
    pub fn new(file_bytes: &[u8], _sound_output: todo!()) -> Self {
        let decoder = Decoder::new(file_bytes);
        // let length = 0usize;
        // while let Some(frame) = decoder.peek() {
        //     if let Frame::Audio(audio) = frame {
        //         length += audio.sample_count() as f64 / audio.sample_rate() as f64;
        //         decoder.skip(1);
        //     }
        // }
        let audio = decoder
            .by_ref()
            .filter_map(|frame| match frame {
                Frame::Audio(audio) => Some(audio),
                _ => None,
            })
            .collect();

        Self {
            audio,
            state: Mp3State::Ready,
        }
    }
    pub fn play_bytes(&self) {
        todo!()
    }
}

impl Iterator for Decoder {
    type Item = Frame<'_, '_>;
    fn next(&mut self) -> Option<Self::Item> {
        self.next()
    }
}
