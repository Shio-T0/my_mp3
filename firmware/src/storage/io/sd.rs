use embassy_stm32::{
    mode::Async,
    spi::{Error, Spi, mode::Master},
};
use hadris_fat::r#async::{Read, read::FileReader};

struct DeviceReader<'d> {
    spi: Spi<'d, Async, Master>,
}

impl<'d> DeviceReader<'d> {
    pub fn new(spi: Spi<'d, Async, Master>) -> Self {
        Self { spi }
    }
}

impl<'d> Read for DeviceReader<'d> {
    type Error = Error;
    async fn read(&mut self, buf: &mut [u8]) -> hadris_fat::r#async::IoResult<usize, Self::Error> {
        self.spi.read(buf).await
    }
    async fn read_exact(&mut self, buf: &mut [u8]) -> hadris_fat::r#async::IoResult<()> {}
}

pub struct SdCard {
    file: Option<FileReader<'a>>,
}

impl SdCard {
    pub fn set_current_file() {}
}
