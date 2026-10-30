pub enum BufferState {
    Busy,
    Free,
}
pub struct Buffer<'a, const SIZE: u16, T> {
    contents: &'a mut [T; SIZE],
    state: BufferState,
}

impl<'a, const SIZE: u16, T> Buffer<'a, T> {
    pub fn store() {}
}
