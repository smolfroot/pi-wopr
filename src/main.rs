#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

mod constants;
mod display;
mod fonts;
mod web;
mod wifi;

use constants::*;

use core::str::FromStr;
use cyw43::{Control, JoinOptions};
use cyw43_pio::{PioSpi, OVERCLOCK_CLOCK_DIVIDER};
use defmt::*;
use embassy_executor::Spawner;
use embassy_net::{Config as NetConfig, DhcpConfig, StackResources};
use embassy_rp::{
    bind_interrupts,
    clocks::RoscRng,
    gpio::{Level, Output},
    peripherals::PIO0,
    pio::{InterruptHandler as PioInterruptHandler, Pio},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
use embassy_time::{Duration, Timer};
use picoserve::{make_static, AppRouter, AppWithStateBuilder};
use rand_core::RngCore;
use static_cell::StaticCell;

use {defmt_rtt as _, panic_probe as _};

bind_interrupts!(
    struct Irqs {
        PIO0_IRQ_0 => PioInterruptHandler<PIO0>;
    }
);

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

    /* #region Initialize CYW43 */
    let mut pio = Pio::new(PIO0, Irqs);

    let cyw43_fw = include_bytes!("../cyw43-firmware/43439A0.bin");
    let cyw43_clm = include_bytes!("../cyw43-firmware/43439A0_clm.bin");
    let cyw43_pwr = Output::new(PIN_23, Level::Low);
    let cyw43_cs = Output::new(PIN_25, Level::High);
    let cyw43_spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        OVERCLOCK_CLOCK_DIVIDER,
        pio.irq0,
        cyw43_cs,
        PIN_24,
        PIN_29,
        DMA_CH0,
    );

    static CYW43_STATE: StaticCell<cyw43::State> = StaticCell::new();
    let cyw43_state = CYW43_STATE.init(cyw43::State::new());
    let (net_device, mut control, runner) =
        cyw43::new(cyw43_state, cyw43_pwr, cyw43_spi, cyw43_fw).await;
    unwrap!(spawner.spawn(wifi::run_driver(runner)));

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

    unwrap!(spawner.spawn(wifi::run_stack(runner)));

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
    /* #endregion */
    /* #region Initialize Web App */
    let shared_control =
        make_static!(Mutex<CriticalSectionRawMutex, Control<'static>>, Mutex::new(control));

    let app = make_static!(AppRouter<web::AppProps>, web::AppProps.build_app());

    let config = make_static!(
        picoserve::Config::<Duration>,
        picoserve::Config::new(picoserve::Timeouts {
            start_read_request: Some(Duration::from_secs(5)),
            read_request: Some(Duration::from_secs(1)),
            write: Some(Duration::from_secs(1))
        })
        .keep_connection_alive()
    );

    unwrap!(spawner.spawn(web::serve(
        0,
        stack,
        app,
        config,
        web::AppState { shared_control }
    )));

    let display = display::init(SPI0, PIN_2, PIN_3, PIN_5);

    unwrap!(spawner.spawn(web::heartbeat(shared_control)));
    unwrap!(spawner.spawn(display::update(display)));
}
