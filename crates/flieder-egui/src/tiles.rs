//! Tile behaviour with host-owned content, identity, persistence and commands.

use crate::{ControlLayout, ViewTheme, navigation, typography};
use egui::accesskit::Role;
use egui::{Color32, Id, Response, Sense, Stroke, Style, Ui, Visuals, WidgetInfo, WidgetText};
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

    fn tab_ui(
        &mut self,
        tiles: &mut Tiles<Pane>,
        ui: &mut Ui,
        id: Id,
        tile_id: TileId,
        state: &TabState,
    ) -> Response {
        let title = self.tab_title_for_tile(tiles, tile_id);
        let layout = ControlLayout::new(ui, flieder_design::ControlRole::PanelTab);
        let mut font = layout.font.clone();
        if state.active {
            font.family = typography::semibold(ui.style()).family;
        }
        let galley = title.into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font);
        let width = layout
            .padding
            .x
            .mul_add(2.0, galley.size().x)
            .max(layout.minimum.x);
        let (_, rect) = ui.allocate_space(egui::vec2(
            width,
            ui.available_height().max(layout.minimum.y),
        ));
        let response = ui.interact(rect, id, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Tab, ui.is_enabled(), galley.text()));
        ui.ctx()
            .accesskit_node_builder(id, |node| node.set_selected(state.active));
        if ui.is_rect_visible(rect) && !state.is_being_dragged {
            let surface = layout.surface(rect);
            let ink = navigation::panel_face(ui, &response, surface, state.active);
            ui.painter().galley(
                surface.center() - galley.rect.center().to_vec2(),
                galley,
                ink,
            );
            ViewTheme::focus_inside(ui, &response);
        }
        if response.gained_focus() {
            response.scroll_to_me(Some(egui::Align::Center));
        }
        response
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
        visuals.widgets.noninteractive.weak_bg_fill
    }

    fn tab_bg_color(
        &self,
        visuals: &Visuals,
        _tiles: &Tiles<Pane>,
        _id: TileId,
        state: &TabState,
    ) -> Color32 {
        if state.active {
            visuals.window_fill
        } else {
            visuals.widgets.noninteractive.weak_bg_fill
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
            visuals.window_stroke
        } else {
            Stroke::NONE
        }
    }
}
