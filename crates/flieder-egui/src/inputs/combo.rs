use egui::accesskit::{Action, HasPopup, Role};
use egui::{
    AsIdSalt, Button, Frame, Id, Key, Modifiers, Popup, PopupCloseBehavior, Response, ScrollArea,
    Shape, Style, Ui, UiBuilder, UiKind,
};
use flieder_design::ControlRole;

use super::{Bridge, Choice, Choices, option, roving};
use crate::{ControlLayout, Field, ViewTheme};

const ROWS: f32 = 12.0;

impl<K: Copy + Eq + AsIdSalt> Choices<'_, K> {
    /// Opens a named list at the current choice and returns a key only on confirmation.
    #[must_use]
    pub fn combo(self, ui: &mut Ui, selected: K) -> Option<K> {
        let current = self.items.iter().find(|item| item.key == selected);
        let value = current.map_or("", |item| item.label);
        let field = Field::new(self.id, self.label, |ui: &mut Ui| opener(ui, value));
        let response = ui.add_enabled(self.items.iter().any(|item| item.enabled), field);
        let popup = self.id.with("popup");
        let open = Popup::is_id_open(ui.ctx(), popup);
        let expanded =
            ui.input(|input| input.has_accesskit_action_request(response.id, Action::Expand));
        let collapsed =
            ui.input(|input| input.has_accesskit_action_request(response.id, Action::Collapse));
        let alt_down = response.has_focus()
            && ui.input_mut(|input| input.consume_key(Modifiers::ALT, Key::ArrowDown));
        let cancel = open
            && ui.input_mut(|input| {
                input.consume_key(Modifiers::NONE, Key::Escape)
                    || input.consume_key(Modifiers::NONE, Key::Tab)
            });
        let toggle = response.clicked() || alt_down;
        let mut chosen = None;
        if open && (cancel || collapsed || toggle || !response.enabled()) {
            close(&response, popup);
        } else if response.enabled() && (open || expanded || toggle) {
            if !open {
                Popup::open_id(ui.ctx(), popup);
            }
            chosen = self.list(ui, &response, popup, selected);
        }
        let visible = Popup::is_id_open(ui.ctx(), popup);
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(Role::ComboBox);
            node.set_has_popup(HasPopup::Listbox);
            node.set_value(value);
            node.set_expanded(visible);
            if response.enabled() {
                node.add_action(if visible {
                    Action::Collapse
                } else {
                    Action::Expand
                });
            }
        });
        if !visible
            && self.bridge == Bridge::AtSpi
            && let Some(item) = current
        {
            self.closed_value(ui, &response, item);
        }
        chosen
    }

    fn closed_value(self, ui: &mut Ui, response: &Response, item: &Choice<'_, K>) {
        let child = UiBuilder::new()
            .scope_id(self.id.with("value").with(item.key))
            .max_rect(response.rect)
            .accessibility_parent(response.id)
            .accessibility_role(Role::MenuListOption)
            .accessibility_label(item.label);
        let mut value = ui.new_child(child);
        value.set_min_size(response.rect.size());
        ui.ctx()
            .accesskit_node_builder(value.unique_id(), |node| node.set_selected(true));
    }

    fn list(self, parent: &Ui, field: &Response, popup: Id, selected: K) -> Option<K> {
        let style = parent.style().clone();
        let result = Popup::from_response(field)
            .id(popup)
            .open_memory(None)
            .info(ViewTheme::detached_info(parent, UiKind::Popup))
            .accessible_name(self.label)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .width(field.rect.width())
            .style(move |target: &mut Style| target.clone_from(&style))
            .show(|ui| {
                let frame = Frame::popup(ui.style());
                let margin = frame.total_margin().sum();
                let layout = ControlLayout::new(ui, ControlRole::Action);
                let height = (ui.ctx().content_rect().height() - margin.y)
                    .min(ROWS.mul_add(layout.minimum.y + layout.size.gap, -layout.size.gap));
                ui.set_width((field.rect.width() - margin.x).max(layout.minimum.x));
                ScrollArea::vertical()
                    .id_salt(popup)
                    .max_height(height)
                    .animated(false)
                    .show(ui, |ui| {
                        let role = Role::ListBoxOption;
                        let active = roving::current(ui, &self, selected, role)?;
                        if !ui.is_sizing_pass()
                            && !ui.memory(|mem| mem.has_focus(self.id.with(active.key)))
                        {
                            ui.memory_mut(|mem| mem.request_focus(self.id.with(active.key)));
                        }
                        option::show(ui, &self, role, active, active.key)
                    })
                    .inner
            })?;
        parent.ctx().accesskit_node_builder(popup, |node| {
            node.set_role(Role::ListBox);
            node.set_label(self.label);
        });
        if result.inner.is_some() || result.response.should_close() {
            close(field, popup);
        }
        result.inner
    }
}

fn close(field: &Response, popup: Id) {
    Popup::close_id(&field.ctx, popup);
    if field.enabled() {
        field.request_focus();
    }
    field.ctx.request_repaint();
}

fn opener(ui: &mut Ui, value: &str) -> Response {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let mut size = layout.minimum;
    size.x = ui.available_width().max(size.x);
    let half = ui.spacing().icon_width * 0.25;
    let padding = ui.spacing().button_padding.x + ui.spacing().icon_width;
    ui.spacing_mut().button_padding.x = padding;
    ui.style_mut().override_font_id = Some(layout.font);
    let response = ui.add(Button::new(value).wrap().min_size(size));
    let centre = response.rect.right_center() - egui::vec2(padding * 0.5, 0.0);
    let stroke = ui.visuals().widgets.inactive.fg_stroke;
    ui.painter().add(Shape::line(
        vec![
            centre + egui::vec2(-half, -half * 0.5),
            centre + egui::vec2(0.0, half * 0.5),
            centre + egui::vec2(half, -half * 0.5),
        ],
        stroke,
    ));
    response
}
