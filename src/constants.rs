use konst::{
    primitive::{parse_u16, parse_usize},
    result::unwrap_ctx,
};

pub const NUM_DISPLAYS: usize = unwrap_ctx!(parse_usize(env!("NUM_DISPLAYS")));

pub const PORT: u16 = unwrap_ctx!(parse_u16(env!("PORT")));

pub const WIFI_SSID: &str = env!("WIFI_SSID");
pub const WIFI_PASSWORD: &str = env!("WIFI_PASSWORD");
pub const HOSTNAME: &str = env!("HOSTNAME");
