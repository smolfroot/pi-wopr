use defmt::unwrap;
use embassy_executor::Spawner;
use embassy_rp::{
    gpio::{Level, Output},
    peripherals::{PIN_2, PIN_3, PIN_5, SPI0},
    spi::{self, Phase, Polarity, Spi},
    Peri,
};
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
use max7219::MAX7219;

use super::task::update;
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

    let spi_bus = Spi::new_blocking_txonly(spi0, pin2, pin3, config);
    let spi_cs = Output::new(pin5, Level::High);

    let spi_device = ExclusiveDevice::new(spi_bus, spi_cs, NoDelay).unwrap();

    let mut display = MAX7219::from_spi(NUM_DISPLAYS, spi_device).unwrap();

    display.power_on().unwrap();
    for i in 0..NUM_DISPLAYS {
        display.set_intensity(i, 0x00).unwrap();
    }

    spawner.spawn(unwrap!(update(display)));
}
