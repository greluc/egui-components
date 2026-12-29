//! Static, polite activity announcements for operations of unknown duration.

use std::collections::VecDeque;

use egui::accesskit::{Live, Role};
use egui::{Frame, Id, Label, Margin, Response, Ui, UiBuilder};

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
