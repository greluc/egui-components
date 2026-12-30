//! Reserved targets with host-owned artwork, activation and release.

mod button;
mod strip;

pub use button::{Button, docked_pair, pair};
pub use strip::{Error, Strip, show, show_docked};
