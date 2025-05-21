use cyw43::Control;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};
use embassy_time::Timer;

mod display;
pub use display::*;

mod web;
pub use web::*;

#[embassy_executor::task]
pub async fn heartbeat(control: &'static Mutex<CriticalSectionRawMutex, Control<'static>>) -> ! {
    loop {
        control.lock().await.gpio_set(0, false).await;
        Timer::after_secs(1).await;
        control.lock().await.gpio_set(0, true).await;
        Timer::after_secs(1).await;
    }
}
