use embassy_stm32::{
    mode::Async,
    spi::{self, Spi, mode::Master},
};
use hadris_fat::r#async::Read;

struct SdBlockDevice<'b> {
    spi: Spi<'b, Async, Master>,
}

impl<'b> SdBlockDevice<'b> {
    async fn init(spi: Spi<'b, Async, Master>) -> Self {
        // TODO: Setup spi
        Self { spi }
    }
    async fn read_blocks(
        &mut self,
        start: hadris_storage::BlockIndex,
        buffer: &mut [u8],
    ) -> Result<(), spi::Error> {
        // TODO: See what to write to get the address
        self.spi.write().await?;

        self.spi.read(buffer).await?;
        Ok(())
    }
}
struct FatDevice<'d> {
    driver: SdBlockDevice<'d>,
    index: hadris_storage::BlockIndex,
}
impl<'d> Read for FatDevice {
    type Error = spi::Error;
    async fn read(&mut self, buf: &mut [u8]) -> hadris_fat::r#async::IoResult<usize, Self::Error> {
        self.driver.read_blocks(self.index, buf)?;
        self.index += 512;
        Ok(512)
    }
    async fn read_exact(&mut self, buf: &mut [u8]) -> hadris_fat::r#async::IoResult<()> {
        loop {
            match self.driver.read_blocks(self.index, buf) {
                Ok(_) => {
                    self.index += 512;
                    break;
                }
                Err(_) => continue,
            }
        }
        Ok(())
    }
}
