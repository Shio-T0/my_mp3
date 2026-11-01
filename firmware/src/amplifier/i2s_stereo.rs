pub struct I2SStereo<T, const SIZE: usize> {
    frames: [Option<T>; SIZE],
}

impl<T, const SIZE: usize> I2SStereo<T> {
    pub fn new() -> Self {
        // TODO: Config I2S

        Self {
            frames: [None; SIZE],
        }
    }
    pub fn set_frames<I: Into<u16>>(&mut self, data: &[I; SIZE]) {
        self.frames = data.iter().map(|&item| Some(item.into())).collect();
    }
    pub fn send_frames(&self) {
        // TODO: Send self.frames over I2S
        todo!()
    }
}
