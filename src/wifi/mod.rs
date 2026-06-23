mod init;
mod task;

pub use init::init;

use cyw43::Control;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex, signal::Signal};

pub type SharedControlMutex = Mutex<CriticalSectionRawMutex, Control<'static>>;
pub type SharedControl = &'static SharedControlMutex;

#[derive(Clone, Copy)]
enum WifiStatus {
    Connecting,
    Up,
    Down,
}

static WIFI_STATUS: Signal<CriticalSectionRawMutex, WifiStatus> = Signal::new();
