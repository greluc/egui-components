#![doc = include_str!("../README.md")]

mod action;
mod activation;
pub mod appearance;
pub mod banner;
mod bidi;
pub mod collections;
mod control_layout;
pub mod density_picker;
pub mod dialog;
#[cfg(feature = "dock")]
pub mod dock;
mod error_marker;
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

/// Reveals the focused control when focus or its position in the content changes.
fn reveal_vertical_focus(ui: &egui::Ui, focus: egui::Id, rect: egui::Rect) {
    let Some(area) = ui
        .stack()
        .iter()
        .find(|entry| entry.kind() == Some(egui::UiKind::ScrollArea))
    else {
        return;
    };
    let clip = ui.clip_rect();
    // Wheel scrolling translates the target and the content origin together.
    let geometry = (
        focus,
        clip.size(),
        rect.height(),
        rect.top() - area.max_rect.top(),
    );
    let changed = ui.data_mut(|data| {
        let id = area.unique_id.with("focused_control");
        if data.get_temp(id) == Some(geometry) {
            false
        } else {
            data.insert_temp(id, geometry);
            true
        }
    });
    let outside = rect.top() < clip.top() || rect.bottom() > clip.bottom();
    if outside && (changed || !ui.memory(|m| m.had_focus_last_frame(focus))) {
        ui.scroll_to_rect(rect, Some(egui::Align::Center));
    }
}
