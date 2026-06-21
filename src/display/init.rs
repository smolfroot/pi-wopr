use embassy_rp::{
    gpio::{Level, Output},
    peripherals::{PIN_2, PIN_3, PIN_5, SPI0},
    spi::{self, Phase, Polarity, Spi},
};
use max7219::MAX7219;

use super::Display;
use crate::NUM_DISPLAYS;

pub fn init(spi0: SPI0, pin2: PIN_2, pin3: PIN_3, pin5: PIN_5) -> Display {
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

    display
}
