use core::mem::transmute;

use embassy_stm32::{
    Peri,
    i2s::{self, Error, I2S},
    spi::{CkPin, I2sSdPin, Instance, TxDma, WsPin},
    time::Hertz,
};

use crate::{
    buffer::{Chunk, U16Convertable},
    irqs::Irqs,
};

pub struct I2SStereo<'d, T: Instance, Sd, Ws, Ck, Tx>
where
    Sd: I2sSdPin<T>,
    Ws: WsPin<T>,
    Ck: CkPin<T>,
    Tx: TxDma<T>,
{
    config: i2s::Config,
    i2s: I2S<'d, u16>,

    peri: Peri<'d, T>,
    sd: Peri<'d, Sd>,
    ws: Peri<'d, Ws>,
    ck: Peri<'d, Ck>,
    txdma: Peri<'d, Tx>,
    txdma_buf: [u16; 512],
    irqs: Irqs,
}
impl<'d, T: Instance, Sd, Ws, Ck, Tx> I2SStereo<'d, T, Sd, Ws, Ck, Tx>
where
    Sd: I2sSdPin<T>,
    Ws: WsPin<T>,
    Ck: CkPin<T>,
    Tx: TxDma<T>,
    Irqs: embassy_stm32::interrupt::typelevel::Binding<
            <Tx as embassy_stm32::dma::ChannelInstance>::Interrupt,
            embassy_stm32::dma::InterruptHandler<Tx>,
        >,
{
    pub fn new(
        mut peri: Peri<'_, T>,
        mut sd: Peri<'_, Sd>,
        mut ws: Peri<'_, Ws>,
        mut ck: Peri<'_, Ck>,
        mut txdma: Peri<'_, Tx>,
        irqs: Irqs,
    ) -> Self {
        let mut config = embassy_stm32::i2s::Config::default();
        config.master_clock = false;
        let mut txdma_buf = [0u16; 512];

        // WARN: ============================================================================
        // WARN:  PROBLEM AROSE: EMBASSY CONSUMES PERIPHERALS -> LOWER LEVEL REWORK REQUIRED
        // WARN: ===========================================================================-

        let i2s = I2S::new_txonly_nomck(peri, sd, ws, ck, txdma, &mut txdma_buf, irqs, config);

        Self {
            config,
            i2s,
            peri,
            sd,
            ws,
            ck,
            txdma,
            txdma_buf,
            irqs,
        }
    }
    pub async fn send_int_frame_chunk<const SIZE: usize>(
        &mut self,
        chunk: Chunk<i16, SIZE>,
    ) -> Result<(), Error> {
        self.i2s
            .write(unsafe { cast_u16(chunk.items_ref()) })
            .await?;
        Ok(())
    }
    pub async fn reconfigure_frequency(&mut self, frequency: Hertz) {
        self.config.frequency = frequency;
        self.i2s.stop().await;
        let mut new_i2s = I2S::new_txonly_nomck(
            p.SPI2, p.PB15, p.PB12, p.PB13, p.DMA1_CH4, txdma_buf, irq, config,
        );
        self.i2s = new_i2s;
        self.i2s.start();
    }
}

unsafe fn cast_u16<const N: usize>(a: &[i16; N]) -> &[u16; N] {
    unsafe { &*(a as *const [i16; N] as *const [u16; N]) }
}
