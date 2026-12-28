#![doc = include_str!("../README.md")]

mod action;
pub mod appearance;
pub mod mode_picker;
mod notice;
#[cfg(feature = "noto-sans")]
pub mod typography;

pub use action::Action;
pub use appearance::Motion;
pub use egui_design as design;
pub use egui_design::Density;
pub use notice::{Notice, NoticeStyle, Severity};
