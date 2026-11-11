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

pub struct Buffer<T, const SIZE: usize>
where
    T: Copy + Num,
{
    contents: [T; SIZE],
    reader_ptr: usize,
    writer_ptr: usize,
    reserved_space: usize,
    item_available: Signal<ThreadModeRawMutex, ()>,
    space_available: Signal<ThreadModeRawMutex, ()>,
}

impl<T, const SIZE: usize> Buffer<T, SIZE>
where
    T: Copy + Num,
{
    /// # Creates a Buffer
    ///
    /// `reserved_space` is the amount of space to use from the begining of the buffer to secure
    /// reading always work
    pub fn new(reserved_space: usize) -> Self {
        Self {
            contents: [T::zero(); SIZE],
            reader_ptr: 0,
            writer_ptr: 0,
            reserved_space,
            item_available: Signal::new(),
            space_available: Signal::new(),
        }
    }
    /// # `store` one item in the Buffer
    ///
    /// `item` implements Copy + Num
    ///
    /// Waits until there is space available, if needed
    pub async fn store(&mut self, item: T) {
        if self.writer_ptr == self.reader_ptr {
            self.space_available.wait().await;
        }
        self.contents[self.writer_ptr] = item;
        self.increase_writer();

        self.item_available.signal(());
    }
    /// # `store` a `slice` inside the Buffer
    ///
    /// `items` is a ref to a slice over T: Copy + Num
    ///
    /// Checks if the slice fits in the currently writable segment, and waits for space / moves the
    /// buffer items if needed
    pub async fn store_slice(&mut self, items: &[T]) {
        // Check if the resulting writer_ptr will be in front of reader_ptr: we wait until that
        // does't happen
        if (self.writer_ptr + items.len() + self.reserved_space) % SIZE >= self.reader_ptr {
            self.space_available.wait().await;
        }
        if self.writer_ptr + items.len() > SIZE {
            let (items_start, items_end) = items.split_at(SIZE - self.writer_ptr);

            // Store the first items that fit
            self.contents[self.writer_ptr..].copy_from_slice(items_start);

            // Move to the area in front of the reserved_space and put the rest there
            self.writer_ptr = self.reserved_space;
            self.contents[self.writer_ptr..items_end.len()].copy_from_slice(items_end);

            // Update writer_ptr
            self.writer_ptr += items_end.len();
            return;
        }
        self.contents[self.writer_ptr..(self.writer_ptr + items.len())].copy_from_slice(items);
        self.writer_ptr += items.len();
    }
    /// # `read` all readable items from the Buffer
    ///
    /// # Returns
    ///
    /// A ref to the array from the reader pointer to the writer pointer or end of the buffer
    pub async fn read_available(&mut self) -> &[T] {
        if self.writer_ptr == self.reader_ptr {
            self.item_available.wait().await;
        }
        if self.writer_ptr > self.reader_ptr {
            return &self.contents[self.reader_ptr..self.writer_ptr];
        }
        &self.contents[self.reader_ptr..]
    }
    /// # `move` the reader_ptr
    ///
    /// `index` is the index you want reader_ptr to be pointing towards
    ///
    /// Use this fuction always after using read_available, otherwise, the same data will always be
    /// read
    pub fn move_reader_to(&mut self, index: usize) {
        self.reader_ptr = index;
    }
    /// # `reorganizes` the Buffer by moving the data from the reader onwards to the begining
    ///
    /// Useful when the last data of the buffer is too little to be useful and the amount is withing
    /// the set reserved_space
    ///
    /// # Panics
    ///
    /// When the reserved_space is too little for the data in front of the reader_ptr.
    pub fn reorganize_buffer(&mut self) {
        if self.contents[self.reader_ptr..].len() > self.reserved_space {
            panic!("Reserved is not enough!")
        }

        // Get the start_index so that the last contents stay within the end of the reserved_space
        let start_index = self.reserved_space - self.contents[self.reader_ptr..].len();
        self.contents.copy_within(self.reader_ptr.., start_index);

        // Move reader so that a new read can start from the begining of the moved data
        self.move_reader_to(start_index);
    }
    fn increase_writer(&mut self) {
        if self.writer_ptr >= SIZE {
            self.writer_ptr = self.reserved_space;
        }
        self.writer_ptr += 1;
    }
}
// TODO: Add writer offset + reader offset
// TODO: Add fuction read_until_write,
