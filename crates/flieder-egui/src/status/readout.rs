use egui::accesskit::{Action, ActionData, Live, Role, ScrollUnit};
use egui::{
    Align, Frame, Id, Label, Layout, Margin, Response, ScrollArea, Sense, TextStyle, Ui, UiBuilder,
    WidgetInfo,
};
use flieder_design::metrics;

use crate::ViewTheme;

/// Shows a complete localised message without a timer or continuous repaint.
/// Keep the identifier stable while work is in progress.
pub fn show(ui: &mut Ui, id: Id, message: &str) -> Response {
    show_named(ui, id, message, message)
}

/// Shows a short message with a distinct name for polite announcements.
pub fn show_named(ui: &mut Ui, id: Id, message: &str, name: &str) -> Response {
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        let response = ui.add(Label::new(message).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(Role::Status);
            node.set_label(if name.trim().is_empty() {
                message
            } else {
                name
            });
            node.set_live(Live::Polite);
        });
        response
    })
    .inner
}

/// A passive readout with two points of vertical padding on either side.
pub fn line(ui: &mut Ui, id: Id, message: &str) -> Response {
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        Frame::new()
            .inner_margin(Margin::symmetric(4, 2))
            .show(ui, |ui| {
                ui.add(Label::new(message).selectable(false).wrap())
            })
            .response
    })
    .inner
}

/// Fills a bounded area with complete, scrollable status messages under one accessible name.
/// Supply a stable ID for keyboard focus and the scroll position.
pub fn details(ui: &mut Ui, id: Id, name: &str, messages: &[&str]) -> Response {
    reading_area(ui, id, name, messages, None)
}

pub(super) fn reading_area(
    ui: &mut Ui,
    id: Id,
    name: &str,
    messages: &[&str],
    offset: Option<f32>,
) -> Response {
    let region = UiBuilder::new()
        .scope_id(id)
        .sense(Sense::focusable_noninteractive())
        .layout(Layout::top_down(Align::Min));
    let clearance = metrics::FOCUS_GAP + metrics::FOCUS_WIDTH;
    let response = Frame::new()
        .inner_margin(f32::from(clearance))
        .show(ui, |ui| {
            ui.scope_builder(region, |ui| history(ui, messages, offset))
                .response
        })
        .inner;
    response.widget_info(|| WidgetInfo::labeled(Role::ScrollView, response.enabled(), name));
    if response.has_focus() {
        ViewTheme::paint_focus(
            ui,
            &response,
            ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
        );
    }
    response
}

fn history(ui: &mut Ui, messages: &[&str], offset: Option<f32>) {
    ui.shrink_clip_rect(ui.available_rect_before_wrap());
    let response = ui.response();
    let mut area = ScrollArea::vertical()
        .auto_shrink([false, false])
        .min_scrolled_height(1.0);
    if let Some(y) = offset {
        area = area.vertical_scroll_offset(y);
    }
    let scroll = area.show_viewport(ui, |ui, viewport| {
        for &message in messages {
            ui.add(Label::new(message).selectable(false).wrap());
        }
        if response.enabled() && ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
            assistive_scroll(ui, response.id, viewport.height());
            if response.has_focus() {
                super::reading_keys(ui, viewport.height());
            }
        }
    });
    let extent = (scroll.content_size.y - scroll.inner_rect.height()).max(0.0);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_scroll_y(f64::from(scroll.state.clamped_offset().y));
        node.set_scroll_y_min(0.0);
        node.set_scroll_y_max(f64::from(extent));
        if response.enabled() && extent > 0.0 {
            node.add_action(Action::ScrollUp);
            node.add_action(Action::ScrollDown);
            node.add_child_action(Action::ScrollIntoView);
        }
    });
}

fn assistive_scroll(ui: &Ui, id: Id, page: f32) {
    let line = ui.text_style_height(&TextStyle::Body);
    let mut delta = 0.0;
    ui.input_mut(|input| {
        input.consume_accesskit_action_requests(id, |request| {
            let amount = if matches!(request.data, Some(ActionData::ScrollUnit(ScrollUnit::Item))) {
                line
            } else {
                super::page_step(page, line)
            };
            if request.action == Action::ScrollUp {
                delta += amount;
            } else if request.action == Action::ScrollDown {
                delta -= amount;
            } else {
                return false;
            }
            true
        });
    });
    if delta != 0.0 {
        ui.scroll_with_delta(egui::vec2(0.0, delta));
    }
}
