use embassy_stm32::{bind_interrupts, dma, peripherals};

bind_interrupts!(pub struct Irqs {
    DMA1_STREAM4 => dma::InterruptHandler<peripherals::DMA1_CH4>;
});
