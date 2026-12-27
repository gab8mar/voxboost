pub mod listener;
pub mod wasapi;

pub use listener::start_volume_listener;
pub use wasapi::{get_master_volume, get_mute, set_master_volume, set_mute, AudioError};
