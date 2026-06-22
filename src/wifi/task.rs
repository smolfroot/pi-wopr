use cyw43_pio::PioSpi;
use embassy_rp::{gpio::Output, peripherals::PIO0};
use embassy_time::Timer;

use super::SharedControl;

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
pub async fn heartbeat(control: SharedControl) -> ! {
    loop {
        control.lock().await.gpio_set(0, false).await;
        Timer::after_secs(1).await;
        control.lock().await.gpio_set(0, true).await;
        Timer::after_secs(1).await;
    }
}
