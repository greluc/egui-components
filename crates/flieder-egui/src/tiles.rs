//! Tile behaviour with host-owned content, identity, persistence and commands.

use egui::{Color32, Stroke, Style, Ui, Visuals, WidgetText};
use egui_tiles::{Behavior, TabState, TileId, Tiles, UiResponse};

mod hosted;

pub use hosted::{PanelLayout, hosted};

/// Places fixed panes in a host's tree with keyboard cycling and the current target size.
/// Keep the pane switcher available independently of native drag gestures.
pub fn behaviour<Pane>(
    title: impl FnMut(&Pane) -> WidgetText,
    render: impl FnMut(&mut Ui, TileId, &mut Pane),
) -> impl Behavior<Pane> {
    Panes { title, render }
}

struct Panes<Title, Render> {
    title: Title,
    render: Render,
}

impl<Pane, Title, Render> Behavior<Pane> for Panes<Title, Render>
where
    Title: FnMut(&Pane) -> WidgetText,
    Render: FnMut(&mut Ui, TileId, &mut Pane),
{
    fn pane_ui(&mut self, ui: &mut Ui, tile_id: TileId, pane: &mut Pane) -> UiResponse {
        (self.render)(ui, tile_id, pane);
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &Pane) -> WidgetText {
        (self.title)(pane)
    }

    fn is_tile_draggable(&self, _tiles: &Tiles<Pane>, _tile_id: TileId) -> bool {
        false
    }

    fn is_container_resizable(&self, _tiles: &Tiles<Pane>, _tile_id: TileId) -> bool {
        false
    }

    fn tab_bar_height(&self, style: &Style) -> f32 {
        style.spacing.interact_size.y
    }

    fn tab_bar_color(&self, visuals: &Visuals) -> Color32 {
        visuals.panel_fill
    }

    fn tab_bg_color(
        &self,
        visuals: &Visuals,
        _tiles: &Tiles<Pane>,
        _id: TileId,
        state: &TabState,
    ) -> Color32 {
        if state.active {
            visuals.widgets.active.bg_fill
        } else {
            visuals.panel_fill
        }
    }

    fn tab_outline_stroke(
        &self,
        visuals: &Visuals,
        _tiles: &Tiles<Pane>,
        _id: TileId,
        state: &TabState,
    ) -> Stroke {
        if state.active {
            visuals.widgets.active.bg_stroke
        } else {
            visuals.window_stroke
        }
    }
}
