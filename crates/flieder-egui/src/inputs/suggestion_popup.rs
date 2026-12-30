use egui::accesskit::Role;
use egui::{
    Button, Id, PointerButton, Popup, Rect, Response, ScrollArea, Sense, Ui, UiBuilder, UiKind,
    WidgetText,
};

use super::Proposition;
use crate::{ViewTheme, status};

pub(super) struct SuggestionPopup<'a, K> {
    pub id: Id,
    pub label: &'a str,
    pub items: &'a [Proposition<'a, K>],
    pub current: usize,
    pub previous: Option<K>,
    pub announcement: &'a str,
}

impl<K> SuggestionPopup<'_, K> {
    pub(super) fn owns_pointer(&self, ui: &Ui) -> bool {
        self.previous.is_some()
            && ui
                .input(|input| input.pointer.interact_pos())
                .and_then(|pos| ui.ctx().layer_id_at(pos))
                .is_some_and(|layer| layer.id == self.id)
    }
}

impl<K: Copy + Eq + Send + Sync + 'static> SuggestionPopup<'_, K> {
    pub(super) fn show(&self, parent: &Ui, editor: &Response, caret: Rect) -> Option<K> {
        let style = parent.style().clone();
        Popup::from_response(editor)
            .id(self.id)
            .open(true)
            .anchor(caret)
            .info(ViewTheme::detached_info(parent, UiKind::Popup))
            .style(move |s: &mut egui::Style| s.clone_from(&style))
            .accessible_name(self.label)
            .show(|ui| {
                status::show(ui, self.id.with("count"), self.announcement);
                ScrollArea::vertical()
                    .max_height(ui.ctx().content_rect().height() * 0.4)
                    .show(ui, |ui| self.options(ui, editor.id))
                    .inner
            })?
            .inner
    }

    fn options(&self, ui: &mut Ui, editor: Id) -> Option<K> {
        let group = UiBuilder::new()
            .scope_id(self.id.with("options"))
            .accessibility_role(Role::ListBox)
            .accessibility_label(self.label);
        let list = ui.scope_builder(group, |ui| {
            let mut accepted = None;
            let press = self.id.with("pressed-option");
            let pressed = ui.input(|input| input.pointer.primary_pressed());
            if pressed {
                ui.data_mut(|data| data.remove::<K>(press));
            }
            for (index, item) in self.items.iter().enumerate() {
                let active = index == self.current;
                let caption = item.detail.map_or_else(
                    || WidgetText::from(item.label),
                    |detail| WidgetText::from(format!("{} · {detail}", item.label)),
                );
                let option = ui.add(
                    Button::selectable(active, caption)
                        .sense(Sense::CLICK)
                        .wrap(),
                );
                ui.ctx().accesskit_node_builder(option.id, |node| {
                    node.set_role(Role::ListBoxOption);
                    node.set_label(item.label);
                    node.set_selected(active);
                    node.set_size_of_set(self.items.len());
                    node.set_position_in_set(index + 1);
                    if let Some(detail) = item.detail {
                        node.set_description(detail);
                    }
                });
                if active {
                    ui.ctx().accesskit_node_builder(editor, |node| {
                        node.set_active_descendant(option.id.accesskit_id());
                    });
                    if self.previous != Some(item.key) {
                        option.scroll_to_me(None);
                    }
                }
                if pressed
                    && (option.is_pointer_button_down_on()
                        || option.clicked_by(PointerButton::Primary))
                {
                    ui.data_mut(|data| data.insert_temp(press, item.key));
                }
                if option.clicked()
                    && (!option.clicked_by(PointerButton::Primary)
                        || ui.data(|data| data.get_temp::<K>(press)) == Some(item.key))
                {
                    accepted = Some(item.key);
                }
            }
            if !ui.input(|input| input.pointer.primary_down()) {
                ui.data_mut(|data| data.remove::<K>(press));
            }
            accepted
        });
        ui.ctx().accesskit_node_builder(editor, |node| {
            node.push_controlled(list.response.id.accesskit_id());
        });
        list.inner
    }
}
