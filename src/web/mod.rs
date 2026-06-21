mod app;
mod routes;
mod task;

pub use app::*;
pub use task::*;

use cyw43::Control;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};

pub type SharedControl = &'static Mutex<CriticalSectionRawMutex, Control<'static>>;
