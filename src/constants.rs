pub const NUM_DISPLAYS: usize = match usize::from_str_radix(env!("NUM_DISPLAYS"), 10) {
    Ok(v) => v,
    Err(_) => panic!("NUM_DISPLAYS must be a valid usize"),
};

pub const PORT: u16 = match u16::from_str_radix(env!("PORT"), 10) {
    Ok(v) => v,
    Err(_) => panic!("PORT must be a valid u16"),
};

pub const WIFI_SSID: &str = env!("WIFI_SSID");
pub const WIFI_PASSWORD: &str = env!("WIFI_PASSWORD");
pub const HOSTNAME: &str = env!("HOSTNAME");

pub const WEB_TASK_POOL_SIZE: usize = match usize::from_str_radix(env!("WEB_TASK_POOL_SIZE"), 10) {
    Ok(v) => v,
    Err(_) => panic!("WEB_TASK_POOL_SIZE must be a valid usize"),
};
