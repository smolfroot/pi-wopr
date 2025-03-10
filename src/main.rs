//! This example test the RP Pico on board LED.
//!
//! It does not work with the RP Pico W board. See wifi_blinky.rs.

#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

mod constants;
pub use constants::*;
mod states;
pub use states::*;
mod tasks;
pub use tasks::*;
mod shared;
pub use shared::*;
mod web_app;
pub use web_app::*;

/* #region Crates */
use core::str::FromStr;
use cyw43::{Control, JoinOptions};
use cyw43_pio::{PioSpi, OVERCLOCK_CLOCK_DIVIDER};
use defmt::*;
use embassy_executor::Spawner;
use embassy_net::{Config as NetConfig, DhcpConfig, Stack, StackResources};
use embassy_rp::{
    bind_interrupts,
    clocks::RoscRng,
    gpio::{Level, Output},
    peripherals::PIO0,
    pio::{InterruptHandler as PioInterruptHandler, Pio},
    spi::{self, Spi},
    Peripherals,
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
use embassy_time::{Duration, Timer};
use max7219::MAX7219;
use picoserve::{make_static, AppRouter, AppWithStateBuilder};
use rand_core::RngCore;
use static_cell::StaticCell;
/* #endregion */

use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(
    struct Irqs {
        PIO0_IRQ_0 => PioInterruptHandler<PIO0>;
    }
);

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let pac = embassy_rp::init(Default::default());
    let shared_pac =
        SharedPAC(make_static!(Mutex<CriticalSectionRawMutex, Peripherals>, Mutex::new(pac)));

    let (control, stack) = initialize_cyw43(shared_pac, spawner).await;
    let shared_control = SharedControl(
        make_static!(Mutex<CriticalSectionRawMutex, Control<'static>>, Mutex::new(control)),
    );

    initialize_web_app(shared_control, stack, spawner).await;

    // Spawn heartbeat task
    spawner.must_spawn(heartbeat(shared_control));

    let display = initialize_display(shared_pac).await;
    unwrap!(spawner.spawn(display_wopr(display)));
}

async fn initialize_cyw43(
    shared_pac: SharedPAC,
    spawner: Spawner,
) -> (Control<'static>, Stack<'static>) {
    let pac = shared_pac.0.lock().await;
    let mut pio = Pio::new(pac.PIO0, Irqs);

    let cyw43_fw = include_bytes!("../cyw43-firmware/43439A0.bin");
    let cyw43_clm = include_bytes!("../cyw43-firmware/43439A0_clm.bin");
    let cyw43_pwr = Output::new(pac.PIN_23, Level::Low);
    let cyw43_cs = Output::new(pac.PIN_25, Level::High);
    let cyw43_spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        OVERCLOCK_CLOCK_DIVIDER,
        pio.irq0,
        cyw43_cs,
        pac.PIN_24,
        pac.PIN_29,
        pac.DMA_CH0,
    );

    static CYW43_STATE: StaticCell<cyw43::State> = StaticCell::new();
    let cyw43_state = CYW43_STATE.init(cyw43::State::new());
    let (net_device, mut control, runner) =
        cyw43::new(cyw43_state, cyw43_pwr, cyw43_spi, cyw43_fw).await;
    unwrap!(spawner.spawn(wifi_task(runner)));

    control.init(cyw43_clm).await;
    control
        .set_power_management(cyw43::PowerManagementMode::PowerSave)
        .await;

    let seed = RoscRng.next_u64();
    info!("Random seed value seeded to {=u64:#X}", seed);

    let mut dhcp_config = DhcpConfig::default();
    dhcp_config.hostname = Some(heapless::String::from_str(HOSTNAME).unwrap());

    let net_config = NetConfig::dhcpv4(dhcp_config);
    static RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();
    let (stack, runner) = embassy_net::new(
        net_device,
        net_config,
        RESOURCES.init(StackResources::new()),
        seed,
    );

    let mac_addr = stack.hardware_address();
    info!("Hardware configured. MAC Address is {}", mac_addr);

    unwrap!(spawner.spawn(net_task(runner)));

    loop {
        match control
            .join(WIFI_SSID, JoinOptions::new(WIFI_PASSWORD.as_bytes()))
            .await
        {
            Ok(_) => break,
            Err(err) => {
                info!("join failed with status={}", err.status);
            }
        }
    }
    // Wait for DHCP, not necessary when using static IP
    info!("waiting for DHCP...");
    while !stack.is_config_up() {
        Timer::after_millis(100).await;
    }
    info!("DHCP is now up!");

    info!("waiting for link up...");
    while !stack.is_link_up() {
        Timer::after_millis(500).await;
    }
    info!("Link is up!");

    info!("waiting for stack to be up...");
    stack.wait_config_up().await;
    info!("Stack is up!");

    return (control, stack);
}

async fn initialize_web_app(
    shared_control: SharedControl,
    stack: Stack<'static>,
    spawner: Spawner,
) -> () {
    let app = make_static!(AppRouter<AppProps>, AppProps.build_app());

    let config = make_static!(
        picoserve::Config::<Duration>,
        picoserve::Config::new(picoserve::Timeouts {
            start_read_request: Some(Duration::from_secs(5)),
            read_request: Some(Duration::from_secs(1)),
            write: Some(Duration::from_secs(1))
        })
        .keep_connection_alive()
    );

    spawner.must_spawn(web_task(0, stack, app, config, AppState { shared_control }));
}

async fn initialize_display(
    shared_pac: SharedPAC,
) -> MAX7219<
    max7219::connectors::SpiConnectorSW<
        Spi<'static, embassy_rp::peripherals::SPI0, spi::Blocking>,
        Output<'static>,
    >,
> {
    let pac = shared_pac.0.lock().await;
    let mut display_spi_config = spi::Config::default();
    display_spi_config.frequency = 10_000_000u32;
    let display_spi = Spi::new_blocking_txonly(pac.SPI0, pac.PIN_2, pac.PIN_3, display_spi_config);
    let mut display = MAX7219::from_spi_cs(
        NUM_DISPLAYS,
        display_spi,
        Output::new(pac.PIN_5, Level::Low),
    )
    .unwrap();
    display.power_on().unwrap();
    for i in 0..NUM_DISPLAYS {
        display.set_intensity(i, 0x00).unwrap();
    }

    return display;
}
