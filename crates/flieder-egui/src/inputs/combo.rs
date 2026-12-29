use egui::accesskit::{Action, HasPopup, Role};
use egui::{
    AsIdSalt, Button, Frame, Id, Key, Modifiers, Popup, PopupCloseBehavior, Response, ScrollArea,
    Shape, Style, Ui, UiBuilder, UiKind,
};
use flieder_design::ControlRole;

use super::{Bridge, Choice, Choices, choices, option, roving};
use crate::{ControlLayout, Field, ViewTheme};

/// Independent selection and adjacent command results.
#[must_use]
pub struct PickerResponse<K> {
    /// The combo's opening and confirmation.
    pub list: ComboResponse<K>,
    /// Whether the separate command was activated.
    pub action: bool,
}

const ROWS: f32 = 12.0;

/// The opener and the independent events produced by one combo box.
#[must_use]
pub struct ComboResponse<K> {
    /// The closed field, including its focus and geometry.
    pub response: Response,
    /// The list transitioned from closed to open in this pass.
    pub opened: bool,
    /// The user explicitly accepted this key, possibly the current one.
    pub confirmed: Option<K>,
}

impl<K: Copy + Eq + AsIdSalt> Choices<'_, K> {
    /// Places a one-shot command after a selector without adding a selectable sentinel.
    pub fn combo_with_action(
        self,
        ui: &mut Ui,
        selected: Option<K>,
        fallback: &str,
        label: &str,
    ) -> PickerResponse<K> {
        let list = self.combo_response(ui, selected, fallback);
        let action = ui
            .add(crate::Action::new(self.id.with("command"), label))
            .clicked();
        PickerResponse { list, action }
    }

    /// Opens a named list at the current choice and returns a key only on confirmation.
    /// Confirming the current choice returns `Some(selected)`.
    #[must_use]
    pub fn combo(self, ui: &mut Ui, selected: K) -> Option<K> {
        self.combo_response(ui, Some(selected), "").confirmed
    }

    /// Shows a fallback for an absent key and reports opening and confirmation separately.
    /// Draw before handling the host's default action.
    pub fn combo_response(
        self,
        ui: &mut Ui,
        selected: Option<K>,
        fallback: &str,
    ) -> ComboResponse<K> {
        let current = self.items.iter().find(|item| Some(item.key) == selected);
        let value = current.map_or(fallback, |item| item.label);
        let field = Field::new(self.id, self.label, |ui: &mut Ui| opener(ui, value))
            .native_frame(ui.visuals().button_frame)
            .with_hint(self.hint);
        let field = if self.side { field.side_label() } else { field };
        let response = ui.add_enabled(self.items.iter().any(|item| item.enabled), field);
        let popup = self.id.with("popup");
        let open = Popup::is_id_open(ui.ctx(), popup);
        let expanded =
            ui.input(|input| input.has_accesskit_action_request(response.id, Action::Expand));
        let collapsed =
            ui.input(|input| input.has_accesskit_action_request(response.id, Action::Collapse));
        let enabled = response.enabled() && ui.memory(|mem| mem.allows_interaction(ui.layer_id()));
        let focused = response.has_focus();
        let shortcut = enabled
            && ui.input_mut(|input| {
                (focused && input.consume_key(Modifiers::ALT, Key::ArrowDown))
                    || self
                        .access
                        .is_some_and(|key| input.consume_key(Modifiers::ALT, key))
            });
        let cancel = enabled
            && open
            && (crate::Action::take_cancel(ui)
                || ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Tab)));
        let toggle = response.clicked() || shortcut;
        let mut chosen = None;
        let lost = open
            && ui
                .data(|data| data.get_temp::<Id>(popup))
                .is_some_and(|id| {
                    !self
                        .items
                        .iter()
                        .any(|item| item.enabled && self.id.with(item.key) == id)
                });
        if open && !enabled {
            Popup::close_id(ui.ctx(), popup);
        } else if open && (lost || cancel || collapsed || toggle) {
            close(&response, popup);
        } else if enabled && (open || expanded || toggle) {
            if !open {
                roving::reset(ui, self.id);
                Popup::open_id(ui.ctx(), popup);
            }
            chosen = self.list(ui, &response, popup, selected);
        }
        if open || (enabled && focused) {
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
        }
        let visible = Popup::is_id_open(ui.ctx(), popup);
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(Role::ComboBox);
            node.set_has_popup(HasPopup::Listbox);
            node.set_value(value);
            node.set_expanded(visible);
            if let Some(key) = self.access {
                node.set_access_key(key.name());
            }
            if enabled {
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
        ComboResponse {
            response,
            opened: !open && visible,
            confirmed: chosen,
        }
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

    fn list(self, parent: &Ui, field: &Response, popup: Id, selected: Option<K>) -> Option<K> {
        let style = parent.style().clone();
        let size = parent.ctx().content_rect().size();
        let width = field.rect.width().min(size.x);
        let result = Popup::from_response(field)
            .id(popup)
            .open_memory(None)
            .info(ViewTheme::detached_info(parent, UiKind::Popup))
            .accessible_name(self.label)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .width(width)
            .style(move |target: &mut Style| target.clone_from(&style))
            .show(|ui| {
                let frame = Frame::popup(ui.style());
                let margin = frame.total_margin().sum();
                let layout = ControlLayout::new(ui, ControlRole::Action);
                let height = (size.y - margin.y)
                    .min(ROWS.mul_add(layout.minimum.y + layout.size.gap, -layout.size.gap));
                ui.set_width((width - margin.x).max(layout.minimum.x));
                ScrollArea::vertical()
                    .id_salt(popup)
                    .min_scrolled_height(0.0)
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
                        ui.data_mut(|data| data.insert_temp(popup, self.id.with(active.key)));
                        option::show(ui, &self, role, active, active.key)
                    })
                    .inner
            })?;
        parent.ctx().accesskit_node_builder(popup, |node| {
            let rect = result.response.rect;
            node.set_role(Role::ListBox);
            node.set_label(self.label);
            node.set_bounds(choices::bounds(rect));
            node.set_clips_children();
        });
        if result.inner.is_some() || result.response.should_close() {
            close(field, popup);
        }
        result.inner
    }
}

fn close(field: &Response, popup: Id) {
    Popup::close_id(&field.ctx, popup);
    field.request_focus();
    field.ctx.request_repaint();
}

fn opener(ui: &mut Ui, value: &str) -> Response {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let mut size = layout.minimum;
    let bounds = ui.ctx().content_rect().size();
    size.x = ui.available_width().min(bounds.x).max(size.x);
    let half = ui.spacing().icon_width * 0.25;
    let padding = ui.spacing().button_padding.x + ui.spacing().icon_width;
    ui.spacing_mut().button_padding.x = padding;
    let inset = ui.spacing().button_padding;
    let height = ui.available_height().min(bounds.y).max(size.y);
    let text = ui.painter().layout(
        value.to_owned(),
        layout.font,
        ui.visuals().text_color(),
        padding.mul_add(-2.0, size.x).max(1.0),
    );
    let response = if inset.y.mul_add(2.0, text.size().y) <= height {
        ui.add(Button::new(text).min_size(size))
    } else {
        size.y = height;
        let field = ui.add(Button::new("").min_size(size));
        let inner = field.rect.shrink2(inset);
        let mut content = ui.new_child(UiBuilder::new().max_rect(inner));
        ScrollArea::vertical()
            .id_salt(field.id)
            .min_scrolled_height(0.0)
            .max_height(inner.height())
            .animated(false)
            .show(&mut content, |ui| {
                ui.set_min_size(text.size());
                ui.painter()
                    .galley(ui.min_rect().min, text, ui.visuals().text_color());
            });
        field
    };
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
