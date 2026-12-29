use egui::accesskit::{Orientation, Role};
use egui::{Align, AsIdSalt, Id, Layout, Memory, Popup, Ui, UiBuilder, WidgetInfo};
use flieder_design::ControlRole;

use super::Choices;
use crate::{ControlLayout, navigation};

impl<K: Copy + Eq + AsIdSalt> Choices<'_, K> {
    /// Pairs the selected page with vertical tabs or a compact selector.
    /// Supply the minimum content width in logical points at standard text size.
    #[must_use]
    pub fn pages(
        self,
        ui: &mut Ui,
        selected: K,
        minimum_width: f32,
        draw: impl FnOnce(&mut Ui),
    ) -> Option<K> {
        let panel = self.id.with("page").with(selected);
        let name = self
            .items
            .iter()
            .find(|item| item.key == selected)
            .map_or("", |item| item.label);
        let page = |ui: &mut Ui| {
            let response = navigation::tab_panel(ui, panel, name, draw).response;
            response.widget_info(|| WidgetInfo::labeled(Role::TabPanel, response.enabled(), name));
        };
        let selector = self.id.with("selector");
        let previous = ui
            .data_mut(|data| data.remove_temp::<Option<Id>>(selector))
            .flatten();
        let focused = ui.memory(Memory::focused);
        let on_item = self
            .items
            .iter()
            .any(|item| Some(self.id.with(item.key)) == focused);
        let Some(width) = self.tab_width(ui, minimum_width) else {
            let result = self.combo_response(ui, Some(selected), "");
            let field = result.response;
            if previous.is_none() && on_item && field.enabled() {
                field.request_focus();
            }
            ui.data_mut(|data| data.insert_temp(selector, Some(field.id)));
            page(ui);
            return result.confirmed;
        };
        if let Some(field) = previous {
            Popup::close_id(ui.ctx(), self.id.with("popup"));
            if ui.is_enabled()
                && (focused == Some(field) || on_item)
                && let Some(item) = self
                    .items
                    .iter()
                    .find(|item| item.key == selected && item.enabled)
            {
                ui.memory_mut(|mem| mem.request_focus(self.id.with(item.key)));
            }
        }
        ui.horizontal_top(|ui| {
            let column = UiBuilder::new()
                .scope_id(self.id)
                .layout(Layout::top_down(Align::Min))
                .accessibility_role(Role::TabList)
                .accessibility_label(self.label);
            let tabs = ui.scope_builder(column, |ui| {
                ui.set_width(width);
                self.choose(ui, selected, Role::Tab)
            });
            tabs.response
                .widget_info(|| WidgetInfo::labeled(Role::TabList, ui.is_enabled(), self.label));
            ui.ctx().accesskit_node_builder(self.id, |node| {
                node.set_orientation(Orientation::Vertical);
            });
            ui.ctx()
                .accesskit_node_builder(self.id.with(selected), |node| {
                    node.push_controlled(panel.accesskit_id());
                });
            ui.vertical(page);
            tabs.inner
        })
        .inner
    }

    fn tab_width(&self, ui: &Ui, minimum_width: f32) -> Option<f32> {
        let layout = ControlLayout::new(ui, ControlRole::Action);
        let width = self
            .items
            .iter()
            .map(|item| {
                ui.painter()
                    .layout_no_wrap(
                        item.label.to_owned(),
                        layout.font.clone(),
                        ui.visuals().text_color(),
                    )
                    .size()
                    .x
            })
            .fold(0.0, f32::max);
        let tabs = (width.ceil() + ui.spacing().icon_width + ui.spacing().icon_spacing)
            .max(layout.minimum.x);
        let scale = (layout.font.size / layout.size.label).max(1.0);
        let required = minimum_width.mul_add(scale, tabs + ui.spacing().item_spacing.x);
        (ui.available_width() >= required).then_some(tabs)
    }
}
