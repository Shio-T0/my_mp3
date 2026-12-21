use embassy_stm32::{gpio::Output, spi::Config, time::Hertz};
use embassy_time::Delay;
use embedded_hal_bus::spi::ExclusiveDevice;
use sdmmc_async::{File, Name, SpiSdCard, Volume};

use crate::{
    path::Path,
    storage::{
        Bus, Card,
        error::StorageError,
        io::{error::SdError, structure::Tree},
    },
};

const INIT_FREQUENCY: Hertz = Hertz(400_000);
const FAST_FREQUENCY: Hertz = Hertz(16_000_000);

pub struct SdCard<'d> {
    file_structure: Tree<10, 200>,
    volume: Volume<Card<'d>>,
    current_file: Option<File>,
    current_playlist: Option<Name>,
}

impl<'d> SdCard<'d> {
    /// Creates a new SdCard
    pub async fn new(mut spi: Bus<'d>, mut cs: Output<'d>) -> Result<Self, SdError> {
        SdCard::change_spi_frequency(&mut spi, INIT_FREQUENCY);

        cs.set_high();
        let Ok(device) = ExclusiveDevice::new(spi, cs, Delay);

        let mut card = SpiSdCard::new(device, Delay).await?;

        SdCard::change_spi_frequency(card.spi_mut().bus_mut(), FAST_FREQUENCY);

        let mut volume = Volume::mount(card).await?;

        let tree: Tree<10, 200> = Tree::init(&mut volume).await?;

        Ok(Self {
            file_structure: tree,
            volume,
            current_file: None,
            current_playlist: None,
        })
    }
    fn change_spi_frequency(spi: &mut Bus<'_>, frequency: Hertz) -> Result<(), ()> {
        let mut config = Config::default();
        config.frequency = frequency;
        config.miso_pull = embassy_stm32::gpio::Pull::Up;
        spi.set_config(&config)?;
        Ok(())
    }
    /// Set the file to read
    ///
    /// This must be used before any reading operation
    pub fn set_current_file(&mut self, track_path: Path) -> Result<(), StorageError> {
        self.current_playlist = Some(track_path.playlist_name);
        self.current_file = Some(
            self.file_structure
                .get_song_from_path(track_path)?
                .into_file(),
        );
        Ok(())
    }
    /// Reads next `SIZE` bytes
    ///
    /// Returns
    ///
    /// The array of read bytes
    pub async fn read_next<const SIZE: usize>(&mut self) -> Result<[u8; SIZE], StorageError> {
        let mut buf = [0u8; SIZE];
        let mut file = match self.current_file {
            Some(file) => file,
            None => return Err(StorageError::FileNotSet),
        };
        let byte_count = match self.volume.read_file(&mut file, &mut buf).await {
            Ok(bytes) => bytes,
            Err(err) => return Err(StorageError::SdError(err.into())),
        };
        if byte_count == 0 {
            return Err(StorageError::FileEnded);
        }
        Ok(buf)
    }
    // Pick the next file on the current playlist
    fn next_file(&mut self) -> Result<(), StorageError> {
        let current_playlist = match self.current_playlist {
            Some(playlist) => playlist,
            None => return Err(StorageError::PlaylistNotSet),
        };
        let next_file_path = self
            .file_structure
            .next_file_in_playlist(current_playlist)?;
        self.current_file = Some(
            self.file_structure
                .get_song_from_path(next_file_path)?
                .into_file(),
        );

        Ok(())
    }
}
