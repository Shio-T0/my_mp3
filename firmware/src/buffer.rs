use core::task::Poll;

use embassy_sync::{blocking_mutex::raw::RawMutex, signal::Signal};
use heapless::Deque;

pub enum BufferState {
    Empty,
    Populated,
    Full,
}
pub struct Buffer<T, const SIZE: u16> {
    contents: Deque<T, SIZE>,
    pub state: BufferState,
}

impl<T, const SIZE: u16> Buffer<T> {
    /// Creates a FIFO Buffer
    ///
    /// Basically a Deque with a state
    pub fn new() -> Self {
        Self {
            contents: Deque::new(),
            state: BufferState::Empty,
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
    // TODO: Make this async (just to wait until the chunk size is available)
    pub async fn load_chunk<const N: usize>(&mut self) -> Option<[T; N]> {
        if self.contents.len() < N {
            return None;
        }
        let mut chunk = [T; N];

        for item in chunk.iter_mut() {
            *item = self.contents.pop_front().unwrap();
        }
        Some(chunk)
    }
}
