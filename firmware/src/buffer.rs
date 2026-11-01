use core::task::Poll;

use embassy_sync::{blocking_mutex::raw::RawMutex, signal::Signal};
use heapless::Deque;

use crate::buffer::ChunkState::Pending;

#[repr(u8)]
pub enum BufferState {
    Empty,
    Populated,
    Full,
}
enum ChunkState {
    Ready,
    Pending,
}
pub struct Buffer<T, const SIZE: u16> {
    contents: Deque<T, SIZE>,
    pub state: BufferState,
    chunk_available: Signal,
    chunk_size: usize,
}

impl<T, const SIZE: u16> Buffer<T> {
    /// Creates a FIFO Buffer
    ///
    /// Basically a Deque with a state
    pub fn new() -> Self {
        Self {
            contents: Deque::new(),
            state: BufferState::Empty,
            chunk_available: Signal::new(),
            chunk_size: 0,
        }
    }
    /// `Store` items in the Buffer
    ///
    /// `item` is any type
    ///
    /// Updates Buffer.state
    ///
    /// Returns
    ///
    /// `Ok(())` or `Err(item)`
    pub fn store(&mut self, item: T) -> Result<(), T> {
        self.contents.push_back(item)?;

        if self.contents.is_full() {
            self.state = BufferState::Full;
        } else if self.state != BufferState::Populated {
            self.state = BufferState::Populated;
        }
        if self.contents.len() >= self.chunk_size {
            self.chunk_available.signal(());
        }

        Ok(())
    }
    /// `Load` items from the Buffer
    ///
    /// Updates Buffer.state
    ///
    /// Returns
    ///
    /// `Some(item)`, being `item` the first item to enter the buffer
    /// `None` if no item to load
    pub fn load(&mut self) -> Option<T> {
        let item = self.contents.pop_front();
        if self.contents.is_empty() {
            self.state = BufferState::Empty;
        }
        item
    }
    /// Get a chunk sized `N` from the Buffer
    ///
    /// wait until we get the whole chunk and return it
    pub async fn load_chunk<const N: usize>(&mut self) -> [T; N] {
        self.chunk_size = N;
        loop {
            if self.contents.len() >= N {
                let mut chunk = [T; N];

                for item in chunk.iter_mut() {
                    *item = self.contents.pop_front().unwrap();
                }
                return chunk;
            }
            self.chunk_available.wait();
        }
    }
}
