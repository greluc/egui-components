#![doc = include_str!("../README.md")]

mod action;
mod activation;
pub mod appearance;
pub mod banner;
pub mod collections;
mod control_layout;
pub mod density_picker;
pub mod dialog;
#[cfg(feature = "dock")]
pub mod dock;
pub mod feedback;
mod field;
#[cfg(feature = "icons")]
pub mod icons;
pub mod inputs;
pub mod mode_picker;
pub mod navigation;
mod notice;
pub mod preview;
pub mod progress;
pub mod protected_surface;
pub mod reading;
pub mod responsive;
mod search;
pub mod segmented;
pub mod selection;
pub mod status;
pub mod symbol;
pub mod system;
pub mod theme_editor;
pub mod theme_picker;
#[cfg(feature = "tiles")]
pub mod tiles;
pub mod typography;
mod view_theme;
pub mod workspace;

pub use action::Action;
pub use activation::first_presses;
pub use appearance::Motion;
pub use control_layout::ControlLayout;
pub use field::{Field, LabelPosition};
pub use flieder_design as design;
pub use flieder_design::Density;
#[cfg(feature = "fluent")]
pub use flieder_i18n as i18n;
pub use notice::{Notice, NoticeStyle, Severity};
pub use search::SearchEvent;
pub use view_theme::ViewTheme;

fn group_bounds(ui: &egui::Ui, id: egui::Id, visible: egui::Rect) {
    ui.ctx().accesskit_node_builder(id, |node| {
        if visible.is_positive() {
            node.set_bounds(accesskit_bounds(visible));
        }
        node.set_clips_children();
        if !ui.is_enabled() {
            node.set_disabled();
        }
    });
}

fn accesskit_bounds(rect: egui::Rect) -> egui::accesskit::Rect {
    egui::accesskit::Rect {
        x0: rect.min.x.into(),
        y0: rect.min.y.into(),
        x1: rect.max.x.into(),
        y1: rect.max.y.into(),
    }
}
