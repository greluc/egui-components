//! Adapts a tile tree to host-rendered tab groups and separators.

use egui::{Color32, HighlightState, Id, Stroke, Style, Ui, Visuals, WidgetText};
use egui_tiles::{Behavior, SimplificationOptions, Tabs, TileId, Tiles, UiResponse};

/// Geometry and drop feedback for a host-managed panel layout.
/// Supply finite, non-negative dimensions measured in logical points.
#[derive(Clone, Copy, Debug)]
pub struct PanelLayout {
    /// Minimum panel dimension.
    pub minimum: f32,
    /// Space reserved between panels for a separator.
    pub gap: f32,
    /// Outline for a local drop target, or [`Stroke::NONE`] for an external drop.
    pub preview: Stroke,
}

/// Keeps tabs in the tree while the host draws their controls and handles keyboard navigation.
/// Return [`UiResponse::DragStarted`] to drag the rendered pane.
pub fn hosted<Pane>(
    layout: PanelLayout,
    title: impl FnMut(&Pane) -> WidgetText,
    render: impl FnMut(&mut Ui, TileId, &mut Pane) -> UiResponse,
) -> impl Behavior<Pane> {
    Hosted {
        layout,
        title,
        render,
        resize: false,
    }
}

/// Keeps host-rendered tabs and delegates pointer resizing to the tree.
/// Provide equivalent keyboard commands in the host for resizing and moving panes.
pub fn resizable<Pane>(
    layout: PanelLayout,
    title: impl FnMut(&Pane) -> WidgetText,
    render: impl FnMut(&mut Ui, TileId, &mut Pane) -> UiResponse,
) -> impl Behavior<Pane> {
    Hosted {
        layout,
        title,
        render,
        resize: true,
    }
}

struct Hosted<Title, Render> {
    resize: bool,
    layout: PanelLayout,
    title: Title,
    render: Render,
}

impl<Pane, Title, Render> Behavior<Pane> for Hosted<Title, Render>
where
    Title: FnMut(&Pane) -> WidgetText,
    Render: FnMut(&mut Ui, TileId, &mut Pane) -> UiResponse,
{
    fn pane_ui(&mut self, ui: &mut Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        (self.render)(ui, tile_id, pane)
    }

    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        (self.title)(pane)
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..SimplificationOptions::default()
        }
    }

    fn is_tab_bar_visible(&self, _tile_id: TileId, _tabs: &Tabs) -> bool {
        false
    }

    fn tab_bar_height(&self, _style: &Style) -> f32 {
        0.0
    }

    fn cycle_tabs_with_keyboard(&self) -> bool {
        false
    }

    fn is_container_resizable(&self, _tiles: &Tiles<Pane>, _tile_id: TileId) -> bool {
        self.resize
    }

    fn resize_stroke(&self, ui: &Ui, line: Id, state: HighlightState) -> Stroke {
        if self.resize {
            ui.resize_line_stroke(line, state, ui.visuals().window_stroke)
        } else {
            Stroke::NONE
        }
    }

    fn gap_width(&self, _style: &Style) -> f32 {
        self.layout.gap
    }

    fn min_size(&self) -> f32 {
        self.layout.minimum
    }

    fn drag_preview_stroke(&self, _visuals: &Visuals) -> Stroke {
        self.layout.preview
    }

    fn drag_preview_color(&self, _visuals: &Visuals) -> Color32 {
        Color32::TRANSPARENT
    }

    fn dragged_overlay_color(&self, _visuals: &Visuals) -> Color32 {
        Color32::TRANSPARENT
    }
}
