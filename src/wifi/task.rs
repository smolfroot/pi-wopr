use cyw43::JoinOptions;
use cyw43_pio::PioSpi;
use defmt::*;
use embassy_net::Stack;
use embassy_rp::{gpio::Output, peripherals::PIO0};
use embassy_time::Timer;

use super::{SharedControl, WifiStatus, WIFI_STATUS};
use crate::{WIFI_PASSWORD, WIFI_SSID};

#[embassy_executor::task]
pub async fn run_driver(
    runner: cyw43::Runner<'static, cyw43::SpiBus<Output<'static>, PioSpi<'static, PIO0, 0>>>,
) -> ! {
    runner.run().await
}

#[embassy_executor::task]
pub async fn run_stack(mut runner: embassy_net::Runner<'static, cyw43::NetDriver<'static>>) -> ! {
    runner.run().await
}

#[embassy_executor::task]
pub async fn status_led(control: SharedControl) -> ! {
    loop {
        let status = WIFI_STATUS.wait().await;

        loop {
            match status {
                WifiStatus::Connecting => {
                    control.lock().await.gpio_set(0, true).await;
                    Timer::after_millis(100).await;
                    control.lock().await.gpio_set(0, false).await;
                    Timer::after_millis(100).await;
                }
                WifiStatus::Up => {
                    control.lock().await.gpio_set(0, true).await;
                    Timer::after_secs(1).await;
                    control.lock().await.gpio_set(0, false).await;
                    Timer::after_secs(1).await;
                }
                WifiStatus::Down => {
                    control.lock().await.gpio_set(0, true).await;
                    Timer::after_millis(100).await;
                    control.lock().await.gpio_set(0, false).await;
                    Timer::after_millis(100).await;
                    control.lock().await.gpio_set(0, true).await;
                    Timer::after_millis(100).await;
                    control.lock().await.gpio_set(0, false).await;
                    Timer::after_millis(900).await;
                }
            }

            if WIFI_STATUS.signaled() {
                break;
            }
        }
    }
}

#[embassy_executor::task]
pub async fn manage_connection(control: SharedControl, stack: Stack<'static>) -> ! {
    loop {
        WIFI_STATUS.signal(WifiStatus::Connecting);

        while let Err(err) = control
            .lock()
            .await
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
        WIFI_STATUS.signal(WifiStatus::Up);

        stack.wait_link_down().await;

        info!("Link lost, reconnecting...");
        WIFI_STATUS.signal(WifiStatus::Down);

        Timer::after_secs(3).await;
    }
}
