use core::convert::Infallible;

use embassy_stm32::{
    gpio::Output,
    mode::Async,
    spi::{Config, Error, Spi, mode::Master},
    time::Hertz,
};
use embassy_time::Delay;
use embedded_hal_bus::spi::{DeviceError, ExclusiveDevice};
use sdmmc_async::{Name, SpiError, SpiSdCard, Volume};

use crate::storage::io::structure::Tree;

type Bus<'d> = Spi<'d, Async, Master>;
type Device<'d> = ExclusiveDevice<Bus<'d>, Output<'d>, Delay>;
type Card<'d> = SpiSdCard<Device<'d>, Delay>;
const INIT_FREQUENCY: Hertz = Hertz(400_000);
const FAST_FREQUENCY: Hertz = Hertz(16_000_000);

pub struct SdCard<'d> {
    file_structure: Tree<10, 200>,
    current_playlist_name: Option<Name>,
    current_file_name: Option<Name>,
}

impl<'d> SdCard<'d> {
    /// Creates a new SdCard
    pub async fn new<E>(mut spi: Bus<'d>, cs: Output<'d>) -> Result<Self, SpiError<E>>
    where E: From<core::convert::e
    {
        SdCard::change_spi_frequency(&mut spi, INIT_FREQUENCY);

        cs.set_high();
        let Ok(device) = ExclusiveDevice::new(spi, cs, Delay);

        let card = SpiSdCard::new(device, Delay).await?;

        SdCard::change_spi_frequency(card.spi_mut().bus_mut(), FAST_FREQUENCY);

        let volume = Volume::mount(card).await?;

        let tree: Tree<10, 200> = Tree::init(&volume).await?;

        Ok(Self {
            file_structure: tree,
            current_playlist_name: None,
            current_file_name: None,
        })
    }
    fn change_spi_frequency(spi: &mut Bus<'_>, frequency: Hertz) -> Result<(), ()> {
        let mut config = Config::default();
        config.frequency = frequency;
        config.miso_pull = embassy_stm32::gpio::Pull::Up;
        spi.set_config(&config)?;
        Ok(())
    }
    pub fn set_current_file(&mut self, track_id: u16) {}
    /// Reads next `SIZE` bytes
    ///
    /// Returns
    ///
    /// The array of read bytes
    pub fn read_next<const SIZE: usize>(&mut self) -> [u8; SIZE] {
        let buf = [0u8; SIZE];
        // TODO: Load next file bytes
        buf
    }
    // Pick the next file on the current playlist
    // the current playlist restarts itself if there is no more files in front of it by using % on
    // the id
    fn next_file(&mut self) {
        self.current_file_id = self
            .file_structure
            .get_playlist(match self.current_playlist_id {
                Some(id) => id,
                None => 0,
            })
            .next_file(self.current_file_id);
    }
}
