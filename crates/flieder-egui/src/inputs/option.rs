use egui::accesskit::{Action, Role};
use egui::{AsIdSalt, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, WidgetInfo};
use flieder_design::ControlRole;

use super::choices::RadioLayout;
use super::{Choice, Choices};
use crate::segmented::PreviewState;
use crate::{ControlLayout, ViewTheme};

pub(super) fn show<K: Copy + Eq + AsIdSalt>(
    ui: &mut Ui,
    group: &Choices<'_, K>,
    role: Role,
    active: &Choice<'_, K>,
    selected: K,
) -> Option<K> {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let gutter = ui.spacing().icon_width + ui.spacing().icon_spacing;
    let available_width = ui.available_width().max(layout.minimum.x);
    let mut activated = None;
    for (index, item) in group.items.iter().enumerate() {
        if role == Role::ListBoxOption
            && let Some(title) = item.heading
        {
            ui.strong(title);
        }
        let available = item.enabled && ui.is_enabled();
        let sense = if !available {
            Sense::hover()
        } else if active.key == item.key {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let checked = item.key == selected;
        let text = ui.painter().layout(
            item.label.to_owned(),
            layout.font.clone(),
            ui.visuals().text_color(),
            (available_width - gutter).max(1.0),
        );
        let width = match group.radio_layout {
            RadioLayout::Column => available_width,
            RadioLayout::Wrapped => {
                (text.size().x + gutter).clamp(layout.minimum.x, available_width)
            }
        };
        let size = egui::vec2(width, text.size().y.max(layout.minimum.y));
        let (_, rect) = ui.allocate_space(size);
        let response = ui.interact(rect, group.id.with(item.key), sense);
        response.widget_info(|| WidgetInfo::labeled(role, available, item.label));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_selected(checked);
            if role == Role::RadioButton {
                node.set_toggled(checked.into());
            }
            node.set_size_of_set(group.items.len());
            node.set_position_in_set(index + 1);
            if available {
                node.add_action(Action::Focus);
            }
        });
        if available && response.clicked() {
            response.request_focus();
            activated = Some(item.key);
        }
        let sample = ViewTheme::preview_state(ui).map(|state| {
            if item.enabled && item.key == active.key {
                state
            } else {
                PreviewState::Rest
            }
        });
        marker(ui, &response, role, checked, sample);
        let origin = rect.left_center() + egui::vec2(gutter, -text.size().y * 0.5);
        ui.painter().galley(origin, text, ui.visuals().text_color());
        if !item.enabled || ViewTheme::unavailable(ui) {
            dashed(ui, rect);
        }
        if available
            || (item.enabled && item.key == active.key && ViewTheme::preview_state(ui).is_some())
        {
            ViewTheme::paint_input(ui, &response, false);
        }
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
    }
    activated
}

pub(super) fn dashed(ui: &Ui, rect: Rect) {
    ui.painter().extend(Shape::dashed_line(
        &[rect.left_top(), rect.right_top()],
        Stroke::new(1.0, ui.visuals().text_color()),
        4.0,
        3.0,
    ));
}

fn marker(ui: &Ui, response: &Response, role: Role, checked: bool, sample: Option<PreviewState>) {
    let radius = ui.spacing().icon_width * 0.5;
    let centre: Pos2 = response.rect.left_center() + egui::vec2(radius, 0.0);
    let visual = if sample == Some(PreviewState::Rest) {
        ViewTheme::resting_visuals(ui)
    } else if sample.is_some() && sample != Some(PreviewState::Disabled) {
        &ui.visuals().widgets.inactive
    } else {
        ui.style().interact(response)
    };
    if role == Role::RadioButton {
        ui.painter()
            .circle(centre, radius, visual.bg_fill, visual.bg_stroke);
    }
    if checked {
        ui.painter().circle_filled(
            centre,
            radius * 0.6,
            ui.visuals().widgets.active.bg_stroke.color,
        );
    }
    if response.hovered() || sample == Some(PreviewState::Hovered) {
        ui.painter().hline(
            response.rect.x_range(),
            response.rect.bottom(),
            visual.bg_stroke,
        );
    }
}
