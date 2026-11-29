// Fallback values; the auto-updater in `setup` replaces the game version at start-up.
pub const DEFAULT_PROTOCOL: u32 = 225;
pub const DEFAULT_GAME_VER: &str = "5.62";
pub const DEFAULT_FHASH: i32 = -716928004;

pub use crate::setup::{get_fhash, get_game_version, get_protocol};
