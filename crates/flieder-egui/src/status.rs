//! Passive readouts, polite announcements and scrollable message details.

use std::collections::VecDeque;

use egui::accesskit::{Action, ActionData, Live, Role, ScrollUnit};
use egui::{
    Align, Frame, Id, Key, Label, Layout, Margin, Modifiers, Response, ScrollArea, Sense,
    TextStyle, Ui, UiBuilder, WidgetInfo,
};
use flieder_design::metrics;

use crate::ViewTheme;

/// Shows a complete localised message without a timer or continuous repaint.
/// Keep the identifier stable while work is in progress.
pub fn show(ui: &mut Ui, id: Id, message: &str) -> Response {
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        let response = ui.add(Label::new(message).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(Role::Status);
            node.set_label(message);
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
    let region = UiBuilder::new()
        .scope_id(id)
        .sense(Sense::focusable_noninteractive())
        .layout(Layout::top_down(Align::Min));
    let clearance = metrics::FOCUS_GAP + metrics::FOCUS_WIDTH;
    let response = Frame::new()
        .inner_margin(f32::from(clearance))
        .show(ui, |ui| {
            ui.scope_builder(region, |ui| history(ui, messages))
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

fn history(ui: &mut Ui, messages: &[&str]) {
    ui.shrink_clip_rect(ui.available_rect_before_wrap());
    let response = ui.response();
    let scroll = ScrollArea::vertical()
        .auto_shrink([false, false])
        .min_scrolled_height(1.0)
        .show_viewport(ui, |ui, viewport| {
            for &message in messages {
                ui.add(Label::new(message).selectable(false).wrap());
            }
            if response.enabled() && ui.memory(|memory| memory.allows_interaction(ui.layer_id())) {
                assistive_scroll(ui, response.id, viewport.height());
                if response.has_focus() {
                    reading_keys(ui, viewport.height());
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
                page_step(page, line)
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

fn page_step(page: f32, line: f32) -> f32 {
    // Overlap one line so a row split at the viewport edge can be read in full.
    (page - line).max(page * 0.5)
}

pub(crate) fn reading_keys(ui: &Ui, page: f32) {
    let step = page_step(page, ui.text_style_height(&TextStyle::Body));
    let take = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
    if take(Key::Home) {
        ui.scroll_to_rect(ui.min_rect(), Some(Align::TOP));
    } else if take(Key::End) {
        ui.scroll_to_rect(ui.min_rect(), Some(Align::BOTTOM));
    } else if take(Key::PageUp) {
        ui.scroll_with_delta(egui::vec2(0.0, step));
    } else if take(Key::PageDown) {
        ui.scroll_with_delta(egui::vec2(0.0, -step));
    }
}

/// Host-owned stream of ordered, polite updates for one viewport.
#[derive(Debug, Default)]
pub struct Queue {
    pending: VecDeque<String>,
    current: Option<String>,
    frame: Option<u64>,
    sequence: u64,
}

impl Queue {
    /// Appends a localised event, including a distinct occurrence with identical text.
    pub fn push(&mut self, message: impl Into<String>) {
        self.pending.push_back(message.into());
    }

    /// Presents one new event per frame, keeping the last live node stable when idle.
    /// Call in a persistent visible region with the same ID each frame.
    pub fn show(&mut self, ui: &mut Ui, id: Id) -> Option<Response> {
        let frame = ui.ctx().cumulative_frame_nr();
        if self.frame != Some(frame)
            && let Some(message) = self.pending.pop_front()
        {
            self.frame = Some(frame);
            self.sequence = self.sequence.wrapping_add(1);
            self.current = Some(message);
        }
        if !self.pending.is_empty() {
            ui.ctx().request_repaint();
        }
        self.current
            .as_deref()
            .map(|message| show(ui, id.with(self.sequence), message))
    }
}
