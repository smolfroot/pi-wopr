use embassy_time::Duration;
use embassy_time::Timer;
use picoserve::{listen_and_serve_with_state, AppRouter};

use super::{AppProps, AppState, SharedControl};
use crate::PORT;

#[embassy_executor::task]
pub async fn heartbeat(control: SharedControl) -> ! {
    loop {
        control.lock().await.gpio_set(0, false).await;
        Timer::after_secs(1).await;
        control.lock().await.gpio_set(0, true).await;
        Timer::after_secs(1).await;
    }
}

#[embassy_executor::task]
pub async fn serve(
    id: usize,
    stack: embassy_net::Stack<'static>,
    app: &'static AppRouter<AppProps>,
    config: &'static picoserve::Config<Duration>,
    state: AppState,
) -> ! {
    let mut tcp_rx_buffer = [0; 1024];
    let mut tcp_tx_buffer = [0; 1024];
    let mut http_buffer = [0; 2048];

    listen_and_serve_with_state(
        id,
        app,
        config,
        stack,
        PORT,
        &mut tcp_rx_buffer,
        &mut tcp_tx_buffer,
        &mut http_buffer,
        &state,
    )
    .await
}
