mod init;
mod task;

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embedded_hal_bus::spi::{ExclusiveDevice, NoDelay};
pub use init::init;

use embassy_rp::{
    gpio::Output,
    peripherals::SPI0,
    spi::{self, Spi},
};
use max7219::MAX7219;

type Display = MAX7219<
    max7219::connectors::SpiConnector<
        ExclusiveDevice<Spi<'static, SPI0, spi::Blocking>, Output<'static>, NoDelay>,
    >,
>;

#[derive(Clone, Copy, PartialEq)]
pub enum DisplayType {
    WOPR,
    Text,
}

#[derive(Clone, Copy)]
pub enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

pub enum DisplayCommand {
    SetMode(DisplayType),
    SetText(heapless::String<512>),
    SetScrollDirection(Option<ScrollDirection>),
    SetScrollSpeed(u64),
}

pub static DISPLAY_COMMAND: Channel<CriticalSectionRawMutex, DisplayCommand, 8> = Channel::new();
