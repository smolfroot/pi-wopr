use crate::SharedControl;
use embassy_time::Timer;

mod display;
pub use display::*;

mod web;
pub use web::*;

#[embassy_executor::task]
pub async fn heartbeat(control: SharedControl) -> ! {
    loop {
        control.0.lock().await.gpio_set(0, false).await;
        Timer::after_secs(1).await;
        control.0.lock().await.gpio_set(0, true).await;
        Timer::after_secs(1).await;
    }
}
