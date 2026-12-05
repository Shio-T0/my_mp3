use embassy_stm32::{
    mode::Async,
    spi::{Spi, mode::Master},
};
use hadris_fat::r#async::{Read, Seek, SeekFrom};
use hadris_storage::{BlockCount, BlockGeometry, BlockIndex, BlockSize, r#async::BlockDevice};

pub struct SdBlockDevice<'b> {
    spi: Spi<'b, Async, Master>,
    size: BlockSize,
    block_count: BlockCount,
}

impl<'b> SdBlockDevice<'b> {
    pub async fn init(spi: Spi<'b, Async, Master>) -> Self {
        // TODO: Setup spi
        Self {
            spi,
            size: BlockSize::new(512).unwrap(),
            block_count: BlockCount, // TODO: get count
        }
    }
}
impl<'b> BlockDevice for SdBlockDevice<'b> {
    type Error = hadris_fat::r#async::Error;
    fn geometry(&self) -> hadris_storage::BlockGeometry {
        BlockGeometry::new(self.size, self.block_count)
    }
    async fn read_blocks(
        &mut self,
        start: BlockIndex,
        buffer: &mut [u8],
    ) -> hadris_storage::Result<(), Self::Error> {
        // TODO: See what to write to get the address
        self.spi.write().await?;
        self.spi.read(buffer).await?;
        Ok(())
    }
}
// He deserver it
pub struct FatDevice<'d> {
    driver: SdBlockDevice<'d>,
    index: hadris_storage::BlockIndex,
}
impl<'d> FatDevice<'d> {
    pub fn init(driver: SdBlockDevice<'d>) -> Self {
        Self {
            driver,
            index: BlockIndex::default(),
        }
    }
}
impl<'d> Read for FatDevice<'d> {
    type Error = hadris_fat::r#async::Error;
    async fn read(&mut self, buf: &mut [u8]) -> hadris_fat::r#async::IoResult<usize, Self::Error> {
        self.driver.read_blocks(self.index, buf).await?;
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
impl<'d> Seek for FatDevice<'d> {
    type Error = hadris_fat::r#async::Error;
    async fn stream_position(&mut self) -> hadris_fat::r#async::IoResult<u64, Self::Error> {
        Ok(self.index.0)
    }
    async fn seek(
        &mut self,
        pos: hadris_fat::r#async::SeekFrom,
    ) -> hadris_fat::r#async::IoResult<u64, Self::Error> {
        match pos {
            SeekFrom::Start(bytes) => self.index.0 = bytes,
            SeekFrom::Current(bytes) => self.index.0 = (self.index.0 as i64 + bytes) as u64,
            SeekFrom::End(bytes) => {
                self.index.0 = (self.index.0 as i64 + bytes + self.driver.size.get() as i64) as u64
            }
        }
        Ok(self.index.0)
    }
}
