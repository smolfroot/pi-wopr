use picoserve::{AppRouter, Server};

use super::{app::AppProps, CONFIG};
use crate::{PORT, WEB_TASK_POOL_SIZE};

#[embassy_executor::task(pool_size = WEB_TASK_POOL_SIZE)]
pub async fn serve(
    task_id: usize,
    stack: embassy_net::Stack<'static>,
    app: &'static AppRouter<AppProps>,
) -> ! {
    let mut tcp_rx_buffer = [0; 1024];
    let mut tcp_tx_buffer = [0; 1024];
    let mut http_buffer = [0; 2048];

    Server::new(app, &CONFIG, &mut http_buffer)
        .listen_and_serve(task_id, stack, PORT, &mut tcp_rx_buffer, &mut tcp_tx_buffer)
        .await
        .into_never()
}
