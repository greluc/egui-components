use egui::{Color32, Ui};
use flieder_design::{Mode, Palette, WorkspaceColours};

use crate::{ViewTheme, appearance};

impl ViewTheme {
    pub(crate) fn palette_for(ui: &Ui) -> Option<Palette> {
        if let Some(view) = Self::current(ui.stack()) {
            return Some(view.palette);
        }
        let v = ui.visuals();
        Mode::ALL.into_iter().map(Palette::brand).find(|p| {
            appearance::colour(p.canvas) == v.panel_fill
                && appearance::colour(p.panel) == v.window_fill
                && appearance::colour(p.accent) == v.widgets.active.bg_stroke.color
                && appearance::colour(p.border) == v.window_stroke.color
        })
    }
}

/// Resolves panel layers, decorative lines and markers in the current view.
#[must_use]
pub fn colours(ui: &Ui) -> WorkspaceColours<Color32> {
    let v = ui.visuals();
    let mut layers = ViewTheme::palette_for(ui).map_or_else(
        || {
            let mut fallback = Palette::default()
                .workspace()
                .map(|_| v.window_stroke.color);
            fallback.header = v.widgets.noninteractive.weak_bg_fill;
            fallback.divider = v.widgets.noninteractive.bg_stroke.color;
            fallback.plot = v.panel_fill;
            fallback.marker = v.widgets.active.bg_stroke.color;
            fallback.nav_marker = fallback.marker;
            fallback.primary_hover = v.selection.bg_fill;
            fallback.primary_pressed = v.selection.bg_fill;
            fallback
        },
        |p| p.workspace().map(appearance::colour),
    );
    if let Some(pack) = ViewTheme::controls(ui.stack()) {
        layers.marker = appearance::colour(pack.selection.indicator);
        layers.nav_marker = layers.marker;
        layers.primary_edge = appearance::colour(pack.edge);
        layers.primary_hover_edge = layers.primary_edge;
    }
    layers
}
