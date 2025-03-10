use cyw43::Control;
use embassy_rp::Peripherals;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, mutex::Mutex};

#[derive(Clone, Copy)]
pub struct SharedControl(pub &'static Mutex<CriticalSectionRawMutex, Control<'static>>);

#[derive(Clone, Copy)]
pub struct SharedPAC(pub &'static Mutex<CriticalSectionRawMutex, Peripherals>);
