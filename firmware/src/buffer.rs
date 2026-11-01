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
pub struct Chunk<T, const SIZE: usize> {
    contents: [T; SIZE],
}
impl<T, const SIZE: usize> Chunk<T> {
    /// Creates a `Chunk` from an array
    ///
    /// `arr` is any array
    pub fn from(arr: [T; SIZE]) -> Self {
        Self { contents: arr }
    }
    /// Returns the length of the chunk
    pub fn len(&self) -> usize {
        self.contents.len()
    }
    /// Refill the Chunk
    ///
    /// `buffer` is a buffer that contains the same item types as this chunk
    pub fn refill(&mut self, buffer: Buffer<T>) {
        let len = self.contents.len();

        // TODO: Case where buffer has nothing to load
        for i in ..(SIZE - len) {
            self.contents[len + i] = buffer.load().unwrap();
        }
    }
}
pub struct Buffer<'a, T, const SIZE: usize> {
    contents: Deque<T, SIZE>,
    pub state: BufferState,
    chunk_available: Signal,
    detached_chunk: Option<&'a Chunk<T>>,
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
            detached_chunk: None,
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
        if self.detached_chunk.is_some()
            && self.contents.len() >= self.detached_chunk.unwrap().len()
        {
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
    pub async fn load_chunk<const N: usize>(&mut self) -> Chunk<T, N> {
        loop {
            if self.contents.len() >= N {
                let mut chunk = [T; N];

                for item in chunk.iter_mut() {
                    *item = self.contents.pop_front().unwrap();
                }
                let chunk = Chunk::from(chunk);
                self.detached_chunk = Some(&chunk);
                return chunk;
            }
            self.chunk_available.wait();
        }
    }
}
