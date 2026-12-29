//! Opt-in adapters for the egui ecosystem.
//!
//! Apply the view's palette before drawing. Use `appearance::brand` for the greluc default.
//! Enable individual features by module name. The `studio` feature also builds the native host.

#[cfg(feature = "extras")]
pub mod extras;
#[cfg(feature = "icons")]
pub mod icons;
#[cfg(feature = "plot")]
pub mod plot;
#[cfg(feature = "table")]
pub mod table;
#[cfg(all(
    feature = "webview",
    any(target_os = "windows", target_os = "macos", target_os = "linux")
))]
pub mod webview;

#[cfg(feature = "dock")]
pub use flieder_egui::dock;
#[cfg(feature = "tiles")]
pub use flieder_egui::tiles;
