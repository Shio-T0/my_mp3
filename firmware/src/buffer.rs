use core::iter::Iterator;
use embassy_sync::{blocking_mutex::raw::ThreadModeRawMutex, signal::Signal};
use heapless::Deque;
use num_traits::Num;

pub struct Chunk<T, const SIZE: usize>
where
    T: Copy + Num,
{
    contents: [T; SIZE],
    filled: usize,
}
impl<T, const SIZE: usize> Chunk<T, SIZE>
where
    T: Copy + Num,
{
    /// Creates a `Chunk` from an array
    ///
    /// `arr` is any array, assumed to be filled
    pub fn from(arr: [T; SIZE]) -> Self {
        Self {
            contents: arr,
            filled: SIZE,
        }
    }
    /// Returns the filled length of the chunk
    pub fn len(&self) -> usize {
        self.filled
    }
    /// Refill the Chunk
    ///
    /// `buffer` is a buffer that contains the same item types as this chunk
    pub async fn refill_from<const BUF_SIZE: usize>(&mut self, buffer: &mut Buffer<T, BUF_SIZE>) {
        // Load items in order into the available space in the chunk
        let len = self.len();
        for i in 0..(SIZE - len) {
            self.contents[len + i] = buffer.load().await;
        }
    }
    /// Drain content from the front of the array
    ///
    /// `amount` is the amount of array items to remove
    pub fn drain_front(&mut self, amount: usize) {
        // Move items being saved to the begining of the array
        self.contents.copy_within(amount.., 0);

        // Fill the rest with zero
        for i in 0..(SIZE - amount) {
            self.contents[i + amount] = T::zero();
        }

        // Set the new filled length after the update
        self.filled = SIZE - amount;
    }
    pub fn items_ref(&self) -> &[T; SIZE] {
        &self.contents
    }
}
pub trait U16Convertable<const SIZE: usize> {
    fn get_as_u16(&mut self) -> [u16; SIZE];
}

impl<const SIZE: usize> U16Convertable<SIZE> for Chunk<i16, SIZE> {
    fn get_as_u16(&mut self) -> [u16; SIZE] {
        let mut buf = [0u16; SIZE];
        for i in 0..self.len() {
            buf[i] = self.contents[i] as u16;
        }
        buf
    }
}

pub struct Buffer<T, const SIZE: usize>
where
    T: Copy + Num,
{
    contents: Deque<T, SIZE>,
    item_available: Signal<ThreadModeRawMutex, ()>,
    space_available: Signal<ThreadModeRawMutex, ()>,
}

impl<T, const SIZE: usize> Buffer<T, SIZE>
where
    T: Copy + Num,
{
    /// Creates a FIFO Buffer
    ///
    /// Basically a Deque with a state
    pub fn new() -> Self {
        Self {
            contents: Deque::new(),
            item_available: Signal::new(),
            space_available: Signal::new(),
        }
    }
    /// `Store` items in the Buffer
    ///
    /// `item` is any type
    ///
    /// Waits until there is space available, if needed
    pub async fn store(&mut self, item: T) {
        if self.contents.is_full() {
            self.space_available.wait().await;
        }
        unsafe { self.contents.push_back_unchecked(item) };

        self.item_available.signal(());
    }
    /// `Load` items from the Buffer
    ///
    /// Returns
    ///
    /// `item`, waiting for it to be available
    pub async fn load(&mut self) -> T {
        if self.contents.is_empty() {
            self.item_available.wait().await;
        }
        let item = unsafe { self.contents.pop_front_unchecked() };
        self.space_available.signal(());
        item
    }
    /// Get a chunk sized `N` from the Buffer
    ///
    /// wait until we get the whole chunk and return it
    pub async fn load_chunk<const N: usize>(&mut self) -> Chunk<T, N> {
        let mut chunk = [T::zero(); N];
        for i in 0..N {
            chunk[i] = self.load().await;
        }
        Chunk::from(chunk)
    }
    pub async fn store_chunk<const N: usize>(&mut self, chunk: Chunk<T, N>) {
        for item in chunk.contents.iter() {
            self.store(*item).await;
        }
    }
}
