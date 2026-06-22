mod init;
mod task;

pub use init::init;
pub use task::heartbeat;

use cyw43::Control;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};

pub type SharedControlMutex = Mutex<CriticalSectionRawMutex, Control<'static>>;
pub type SharedControl = &'static SharedControlMutex;
