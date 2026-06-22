use core::str::FromStr;

use cyw43::JoinOptions;
use cyw43_pio::{PioSpi, OVERCLOCK_CLOCK_DIVIDER};
use cyw43_setup::{CLM, FW, NVRAM};
use defmt::*;
use embassy_executor::Spawner;
use embassy_net::{Config as NetConfig, DhcpConfig, Stack, StackResources};
use embassy_rp::{
    clocks::RoscRng,
    dma,
    gpio::{Level, Output},
    peripherals::{DMA_CH0, PIN_23, PIN_24, PIN_25, PIN_29, PIO0},
    pio::Pio,
    Peri,
};
use embassy_sync::mutex::Mutex;
use picoserve::make_static;
use static_cell::StaticCell;

use super::{
    task::{run_driver, run_stack},
    SharedControl, SharedControlMutex,
};
use crate::{Irqs, HOSTNAME, WIFI_PASSWORD, WIFI_SSID};

static CYW43_STATE: StaticCell<cyw43::State> = StaticCell::new();
static RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();

pub async fn init(
    spawner: Spawner,
    pio0: Peri<'static, PIO0>,
    pin23: Peri<'static, PIN_23>,
    pin24: Peri<'static, PIN_24>,
    pin25: Peri<'static, PIN_25>,
    pin29: Peri<'static, PIN_29>,
    dma_ch0: Peri<'static, DMA_CH0>,
) -> (Stack<'static>, SharedControl) {
    let pwr = Output::new(pin23, Level::Low);
    let cs = Output::new(pin25, Level::High);
    let mut pio = Pio::new(pio0, Irqs);
    let spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        OVERCLOCK_CLOCK_DIVIDER,
        pio.irq0,
        cs,
        pin24,
        pin29,
        dma::Channel::new(dma_ch0, Irqs),
    );

    let cyw43_state = CYW43_STATE.init(cyw43::State::new());
    let (net_device, mut control, runner) = cyw43::new(cyw43_state, pwr, spi, &FW, &NVRAM).await;
    spawner.spawn(unwrap!(run_driver(runner)));

    control.init(&CLM).await;
    control
        .set_power_management(cyw43::PowerManagementMode::PowerSave)
        .await;

    let seed = RoscRng.next_u64();
    info!("Random seed value seeded to {=u64:#X}", seed);

    let mut dhcp_config = DhcpConfig::default();
    dhcp_config.hostname = Some(heapless::String::from_str(HOSTNAME).unwrap());

    let net_config = NetConfig::dhcpv4(dhcp_config);

    let (stack, runner) = embassy_net::new(
        net_device,
        net_config,
        RESOURCES.init(StackResources::new()),
        seed,
    );

    let mac_addr = stack.hardware_address();
    info!("Hardware configured. MAC Address is {}", mac_addr);

    spawner.spawn(unwrap!(run_stack(runner)));

    while let Err(err) = control
        .join(WIFI_SSID, JoinOptions::new(WIFI_PASSWORD.as_bytes()))
        .await
    {
        info!("join failed with status={}", err);
    }

    info!("waiting for link up...");
    stack.wait_link_up().await;

    info!("waiting for DHCP...");
    stack.wait_config_up().await;

    info!("Stack is up!");

    let shared_control = make_static!(SharedControlMutex, Mutex::new(control));

    (stack, shared_control)
}
