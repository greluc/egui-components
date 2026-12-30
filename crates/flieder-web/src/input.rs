//! Detect confirmed input on a Flieder root without owning the application entry point.

#[cfg(target_arch = "wasm32")]
mod binding;
#[cfg(target_arch = "wasm32")]
mod listener;
#[cfg(target_arch = "wasm32")]
mod picker;
#[cfg(any(test, target_arch = "wasm32"))]
mod report;

#[cfg(target_arch = "wasm32")]
pub use binding::{InputBinding, attach, attach_with_picker};
