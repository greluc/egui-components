use egui::accesskit::{Action, HasPopup, Role};
use egui::{Align, Id, Key, Modifiers, Rect, Response, Sense, Ui, WidgetInfo};
use flieder_design::metrics;

use super::Item;
use super::item::{Kind, Reason};
use crate::ViewTheme;

#[derive(Clone, Copy)]
pub(super) struct Target {
    pub(super) id: Id,
    pub(super) rect: Rect,
    pub(super) stop: Option<Id>,
    pub(super) role: Role,
    pub(super) draggable: bool,
}

impl Target {
    pub(super) fn interact<K>(self, ui: &Ui, item: &Item<'_, K>, active: bool) -> Response {
        let Self {
            id,
            rect,
            stop,
            role,
            draggable,
        } = self;
        let enabled = item.enabled && ui.is_enabled();
        let sense = if !item.enabled && ui.is_enabled() && stop == Some(id) {
            Sense::focusable_noninteractive()
        } else if !enabled {
            Sense::hover()
        } else if stop == Some(id) {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let sense = if enabled && draggable {
            sense | Sense::DRAG
        } else {
            sense
        };
        let response = ui.interact(rect, id, sense);

        response.widget_info(|| WidgetInfo::labeled(role, enabled, item.label));
        ui.ctx().accesskit_node_builder(id, |node| {
            if role == Role::Tab {
                node.set_selected(active);
            }
            if matches!(role, Role::MenuItemRadio | Role::MenuItemCheckBox)
                || matches!(item.kind, Kind::Check(_) | Kind::Radio(_))
            {
                node.set_toggled(active.into());
            }
            if let Some(shortcut) = item.shortcut {
                node.set_keyboard_shortcut(shortcut);
            }
            if let Some(Reason::Inline(reason) | Reason::Tooltip(reason)) = item.reason {
                node.set_description(reason);
            }
            if let Some(key) = item.access {
                node.set_access_key(key.name());
            }
            if enabled {
                node.add_action(Action::Focus);
            }
            if let Kind::Submenu(children) = item.kind
                && !children.is_empty()
            {
                node.set_has_popup(HasPopup::Menu);
            }
        });

        if response.clicked() || (!enabled && response.has_focus()) {
            ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Enter);
                input.consume_key(Modifiers::NONE, Key::Space);
            });
        }
        if response.clicked() {
            response.request_focus();
        }

        response
    }
}

pub(super) fn paint_focus(ui: &Ui, response: &Response, surface: Rect, role: Role) {
    if response.has_focus() {
        ViewTheme::ring(
            ui,
            surface,
            ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
        );
        if role == Role::Tab {
            return;
        }
        let clip = ui.clip_rect();
        let clearance = f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH);
        let height = clearance.mul_add(2.0, response.rect.height());
        let tolerance = 0.5 / ui.ctx().pixels_per_point();
        let outside = response.rect.top() < clip.top() - tolerance
            || response.rect.bottom() > clip.bottom() + tolerance;
        let reflow = reveal_on_reflow(ui, response);
        if response.gained_focus() || (reflow && outside && height <= clip.height()) {
            ui.scroll_to_rect(response.rect.expand(clearance), Some(Align::Center));
        }
    }
}

fn reveal_on_reflow(ui: &Ui, response: &Response) -> bool {
    if !ui
        .stack()
        .iter()
        .any(|entry| entry.kind() == Some(egui::UiKind::Menu))
    {
        return true;
    }
    // A row's position within the scroll content stays fixed during manual scrolling.
    let key = ui.scope_id().with("focus-geometry");
    let row = response.rect.translate(-ui.min_rect().min.to_vec2());
    let geometry = (ui.clip_rect(), row);
    ui.data_mut(|data| {
        if data.get_temp(key) == Some(geometry) {
            false
        } else {
            data.insert_temp(key, geometry);
            true
        }
    })
}
