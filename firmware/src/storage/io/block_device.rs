use embassy_stm32::{
    mode::Async,
    spi::{self, Spi, mode::Master},
};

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
