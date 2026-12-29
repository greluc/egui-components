//! Docked tabs with separate selection, keyboard focus and separator cues.

use egui::accesskit::Role;
use egui::{AsIdSalt, Id, Margin, Memory, Style, Ui, UiBuilder, WidgetText};
use egui_dock::{DockArea, DockState, Error, Style as DockStyle, TabViewer};
use flieder_egui::design::Viewport;
use flieder_egui::navigation::{self, Bar, Event, Item};

/// Derives the tab strip and split handles from the current host style.
#[must_use]
pub fn style(style: &Style) -> DockStyle {
    let mut dock = DockStyle::from_egui(style);
    let visual = &style.visuals;
    let target = style.spacing.interact_size;
    let focus = visual.widgets.active.bg_stroke.color;
    dock.main_surface_border_stroke = visual.window_stroke;
    dock.separator.color_idle = visual.window_stroke.color;
    dock.separator.color_hovered = focus;
    dock.separator.color_dragged = focus;
    dock.tab_bar.bg_fill = visual.panel_fill;
    dock.tab_bar.height = target.y;
    dock.tab_bar.show_scroll_bar_on_overflow = true;
    dock.tab.minimum_width = Some(target.x);
    dock.tab.hline_below_active_tab_name = true;
    dock.tab.tab_body.bg_fill = visual.window_fill;
    dock.tab.inactive.bg_fill = visual.panel_fill;
    dock.tab.inactive.text_color = visual.text_color();
    dock.tab.hovered.bg_fill = visual.widgets.inactive.bg_fill;
    dock.tab.hovered.text_color = visual.text_color();
    for tab in [&mut dock.tab.active, &mut dock.tab.focused] {
        tab.bg_fill = visual.widgets.active.bg_fill;
        tab.text_color = visual.text_color();
    }
    for tab in [
        &mut dock.tab.inactive_with_kb_focus,
        &mut dock.tab.active_with_kb_focus,
        &mut dock.tab.focused_with_kb_focus,
    ] {
        tab.outline_color = focus;
        tab.text_color = visual.text_color();
    }
    dock.overlay.button_border_stroke = visual.window_stroke;
    dock.overlay.button_color = visual.widgets.inactive.bg_fill;
    dock.overlay.selection_color = focus;
    dock
}

/// Shows a fixed dock with a persistent switcher and one task when the arrangement cannot fit.
/// Supply unique panel keys and a measured pane minimum including padding and focus clearance.
///
/// # Errors
/// Returns the dock error if the requested tab or its leaf is unavailable.
pub fn show_fixed<'a, K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    id: Id,
    name: &str,
    state: &mut DockState<K>,
    minimum: f32,
    title: impl Fn(K) -> &'a str,
    draw: impl FnMut(&mut Ui, K),
) -> Result<(), Error> {
    let active = state
        .find_active_focused()
        .map(|(_, key)| *key)
        .or_else(|| state.main_surface_mut().find_active().map(|(_, key)| *key))
        .or_else(|| state.iter_all_tabs().next().map(|(_, key)| *key));
    let Some(mut selected) = active else {
        return Ok(());
    };
    let entries: Vec<_> = state
        .iter_all_tabs()
        .map(|(_, &key)| Item::tab(key, title(key)))
        .collect();
    let switcher = Bar::new(id.with("panels"), name, &entries);
    if let Some(Event::Select(key)) = switcher.tabs(ui, selected) {
        let path = state.find_tab(&key).ok_or(Error::InvalidTab)?;
        state.set_active_tab(path)?;
        state.set_focused_node_and_surface(path.node_path());
        selected = key;
    }

    let width = ui.available_width();
    let leaves = state
        .iter_all_nodes()
        .filter(|(_, node)| node.tabs_count() > 0)
        .count();
    let dock = fixed_style(ui, state);
    let extra = dock.tab_bar.inner_margin.sum();
    let columns = Viewport::columns(
        width,
        minimum + extra.x,
        ui.spacing().item_spacing.x,
        leaves,
    );
    let mut panels = Panels {
        id,
        title,
        draw,
        focused: None,
    };
    if matches!(
        Viewport::from_width(width),
        Viewport::Compact | Viewport::Medium
    ) || columns < leaves
        || (extra.y > 0.0
            && ui.available_height()
                < 2.0 * (dock.tab_bar.height + extra.y + ui.spacing().interact_size.y))
    {
        panels.ui(ui, &mut selected);
    } else {
        let scope = id.with("arrangement");
        ui.scope_builder(UiBuilder::new().scope_id(scope), |ui| {
            DockArea::new(state)
                .id(id.with("dock"))
                .style(dock)
                .show_close_buttons(false)
                .tab_context_menus(false)
                .show_leaf_close_all_buttons(false)
                .show_leaf_collapse_buttons(false)
                .draggable_tabs(false)
                .show_inside(ui, &mut panels);
        });
        if leaves > 1 {
            name_splitters(ui, scope, name);
        }
        if let Some(key) = panels.focused {
            let path = state.find_tab(&key).ok_or(Error::InvalidTab)?;
            state.set_focused_node_and_surface(path.node_path());
        }
    }
    Ok(())
}

fn fixed_style<K>(ui: &Ui, state: &DockState<K>) -> DockStyle {
    let mut dock = style(ui.style());
    let size = ui.spacing().interact_size.max_elem();
    let extra = (size - dock.separator.width).max(0.0);
    dock.separator.extra_interact_width = extra;
    let inset = (ui.spacing().item_spacing + egui::Vec2::splat(extra * 0.5)).ceil();
    let mut clearance = egui::Vec2::ZERO;
    for (_, node) in state.iter_all_nodes() {
        if node.is_horizontal() {
            clearance.x = inset.x;
        }
        if node.is_vertical() {
            clearance.y = inset.y;
        }
    }
    let margin = Margin::from(clearance);
    dock.tab_bar.inner_margin = margin + dock.tab_bar.inner_margin;
    dock.tab_bar.height += margin.sum().y;
    dock.tab.tab_body.inner_margin = margin + dock.tab.tab_body.inner_margin;
    dock
}

fn name_splitters(ui: &Ui, scope: Id, name: &str) {
    let handles = ui.ctx().viewport(|viewport| {
        let Some(tree) = &viewport.this_pass.accesskit_state else {
            return Vec::new();
        };
        let mut handles = Vec::new();
        for (&id, node) in &tree.nodes {
            if node.role() != Role::Splitter || node.label().is_some() || node.is_hidden() {
                continue;
            }
            let mut cursor = id;
            while let Some(&parent) = tree.parent_map.get(&cursor) {
                if parent == scope {
                    handles.push(id);
                    break;
                }
                if tree
                    .nodes
                    .get(&parent)
                    .is_some_and(|node| node.role() == Role::TabPanel)
                {
                    break;
                }
                cursor = parent;
            }
        }
        handles
    });
    for handle in handles {
        ui.ctx()
            .accesskit_node_builder(handle, |node| node.set_label(name));
    }
}

struct Panels<K, Title, Draw> {
    id: Id,
    title: Title,
    draw: Draw,
    focused: Option<K>,
}

impl<'a, K, Title, Draw> TabViewer for Panels<K, Title, Draw>
where
    K: Copy + AsIdSalt,
    Title: Fn(K) -> &'a str,
    Draw: FnMut(&mut Ui, K),
{
    type Tab = K;

    fn id(&mut self, key: &mut K) -> Id {
        self.id.with("tab").with(*key)
    }

    fn title(&mut self, key: &mut K) -> WidgetText {
        (self.title)(*key).into()
    }

    fn ui(&mut self, ui: &mut Ui, key: &mut K) {
        let id = self.id.with("content").with(*key);
        let panel = navigation::tab_panel(ui, id, (self.title)(*key), |ui| (self.draw)(ui, *key));
        if let Some(focus) = ui
            .memory(Memory::focused)
            .and_then(|id| ui.ctx().read_response(id))
            && focus.layer_id == panel.response.layer_id
            && panel.response.rect.contains(focus.rect.center())
        {
            self.focused = Some(*key);
        }
    }

    fn is_closeable(&self, _key: &K) -> bool {
        false
    }

    fn scroll_bars(&self, _key: &K) -> [bool; 2] {
        [false, false]
    }
}
