use embassy_rp::{
    clocks::RoscRng,
    gpio::Output,
    spi::{self, Spi},
};
use embassy_time::Timer;
use max7219::MAX7219;
use rand_core::RngCore;

#[embassy_executor::task]
pub async fn display_wopr(
    mut display: MAX7219<
        max7219::connectors::SpiConnectorSW<
            Spi<'static, embassy_rp::peripherals::SPI0, spi::Blocking>,
            Output<'static>,
        >,
    >,
) {
    let mut displays: [[u8; 8]; crate::NUM_DISPLAYS] = [[0; 8]; crate::NUM_DISPLAYS];
    loop {
        for y in 0..8 {
            for x in 0..crate::NUM_DISPLAYS * 8 {
                let flip = RoscRng.next_u32() % 2;
                if flip == 0 {
                    let flipp = RoscRng.next_u32() % 2;
                    if flipp == 0 {
                        displays[x / 8][y] ^= 0x01 << (x % 8);
                    } else {
                        displays[x / 8][y] ^= 0x00 << (x % 8);
                    }
                } else {
                    continue;
                }
            }
        }

        for disp in 0..crate::NUM_DISPLAYS {
            display.write_raw(disp, &displays[disp]).unwrap();
        }

        let timeflip = RoscRng.next_u32() % 3;
        if timeflip == 0 {
            Timer::after_millis(500).await;
        } else if timeflip == 1 {
            Timer::after_millis(750).await;
        } else {
            Timer::after_millis(1000).await;
        }
    }
}
