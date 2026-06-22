use defmt::unwrap;
use embassy_executor::Spawner;
use embassy_rp::{
    gpio::{Level, Output},
    peripherals::{PIN_2, PIN_3, PIN_5, SPI0},
    spi::{self, Phase, Polarity, Spi},
    Peri,
};
use max7219::MAX7219;

use super::Display;
use crate::NUM_DISPLAYS;

pub fn init(
    spawner: Spawner,
    spi0: Peri<'static, SPI0>,
    pin2: Peri<'static, PIN_2>,
    pin3: Peri<'static, PIN_3>,
    pin5: Peri<'static, PIN_5>,
) {
    let mut config = spi::Config::default();
    config.frequency = 10_000_000u32;
    config.phase = Phase::CaptureOnFirstTransition;
    config.polarity = Polarity::IdleLow;

    let spi = Spi::new_blocking_txonly(spi0, pin2, pin3, config);
    let mut display =
        MAX7219::from_spi_cs(NUM_DISPLAYS, spi, Output::new(pin5, Level::High)).unwrap();

    display.power_on().unwrap();
    for i in 0..NUM_DISPLAYS {
        display.set_intensity(i, 0x00).unwrap();
    }

    spawner.spawn(unwrap!(super::update(display)));
}
