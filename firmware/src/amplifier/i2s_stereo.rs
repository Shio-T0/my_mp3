use defmt::warn;
use embassy_stm32::{
    Peri,
    i2s::{Error, I2S},
    spi::{CkPin, I2sSdPin, Instance, TxDma, WsPin},
    time::Hertz,
};

use crate::irqs::Irqs;

pub struct I2SStereo<'d, T: Instance, Sd, Ws, Ck, Tx>
where
    Sd: I2sSdPin<T>,
    Ws: WsPin<T>,
    Ck: CkPin<T>,
    Tx: TxDma<T>,
{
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
        peri: Peri<'d, T>,
        sd: Peri<'d, Sd>,
        ws: Peri<'d, Ws>,
        ck: Peri<'d, Ck>,
        txdma: Peri<'d, Tx>,
        irqs: Irqs,
    ) -> Self {
        let txdma_buf = [0u16; 512];

        Self {
            peri,
            sd,
            ck,
            ws,
            txdma,
            txdma_buf,
            irqs,
        }
    }
    pub fn start(&mut self, frequency: Hertz) -> I2SLive<'_> {
        let mut config = embassy_stm32::i2s::Config::default();
        config.master_clock = false;
        config.frequency = frequency;

        let mut i2s = I2S::new_txonly_nomck(
            self.peri.reborrow(),
            self.sd.reborrow(),
            self.ws.reborrow(),
            self.ck.reborrow(),
            self.txdma.reborrow(),
            &mut self.txdma_buf,
            self.irqs,
            config,
        );
        i2s.start();
        I2SLive { i2s }
    }
}

pub struct I2SLive<'d> {
    i2s: I2S<'d, u16>,
}
impl<'d> I2SLive<'d> {
    pub async fn send_int_frame_chunk<const SIZE: usize>(
        &mut self,
        chunk: &[i16; SIZE],
    ) -> Result<(), Error> {
        self.i2s.write(unsafe { cast_u16(chunk) }).await?;
        Ok(())
    }
    pub async fn stop(&mut self) {
        self.i2s.stop();
    }
}

unsafe fn cast_u16<const N: usize>(a: &[i16; N]) -> &[u16; N] {
    unsafe { &*(a as *const [i16; N] as *const [u16; N]) }
}
