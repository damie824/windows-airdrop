
pub const DEFAULT_PORT: u16 = 17534;

#[cfg(debug_assertions)]
pub fn get_port() -> u16 {
    use std::env;
    env::var("AIRDROP_PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_PORT)
}

#[cfg(not(debug_assertions))]
pub fn get_port() -> u16 {
    DEFAULT_PORT
}
