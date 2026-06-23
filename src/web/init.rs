use defmt::unwrap;
use embassy_executor::Spawner;
use embassy_net::Stack;
use picoserve::{make_static, AppBuilder, AppRouter};

use crate::WEB_TASK_POOL_SIZE;

use super::{app::AppProps, task::serve};

pub fn init(spawner: Spawner, stack: Stack<'static>) {
    let app = make_static!(AppRouter<AppProps>, AppProps.build_app());

    for task_id in 0..WEB_TASK_POOL_SIZE {
        spawner.spawn(unwrap!(serve(task_id, stack, app)));
    }
}
