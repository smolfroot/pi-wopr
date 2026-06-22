#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

mod constants;
mod display;
mod fonts;
mod web;
mod wifi;

use constants::*;

use defmt::*;
use embassy_executor::Spawner;
use embassy_rp::{
    bind_interrupts, dma,
    peripherals::{DMA_CH0, PIO0},
    pio,
};

use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>;
});

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let pac = embassy_rp::init(Default::default());
    let embassy_rp::Peripherals {
        PIN_2,
        PIN_3,
        PIN_5,
        PIN_23,
        PIN_25,
        PIN_24,
        PIN_29,
        DMA_CH0,
        SPI0,
        PIO0,
        ..
    } = pac;

    let (stack, control) = wifi::init(spawner, PIO0, PIN_23, PIN_24, PIN_25, PIN_29, DMA_CH0).await;
    web::init(spawner, stack);
    display::init(spawner, SPI0, PIN_2, PIN_3, PIN_5);

    spawner.spawn(unwrap!(wifi::heartbeat(control)));
}
