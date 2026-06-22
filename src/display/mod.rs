mod init;
mod task;

pub use init::init;
use task::update;

use embassy_rp::{
    gpio::Output,
    spi::{self, Spi},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
use max7219::MAX7219;

#[derive(Clone, Copy)]
pub enum DisplayType {
    WOPR,
    Text,
}

pub type Display = MAX7219<
    max7219::connectors::SpiConnectorSW<
        Spi<'static, embassy_rp::peripherals::SPI0, spi::Blocking>,
        Output<'static>,
    >,
>;

pub type SharedDisplayType = &'static Mutex<CriticalSectionRawMutex, DisplayType>;
pub type SharedText = &'static Mutex<CriticalSectionRawMutex, &'static str>;
