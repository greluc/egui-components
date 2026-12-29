use std::collections::VecDeque;
use std::time::Duration;

use egui::{Id, Response, Ui};

use super::toast::{Toast, ToastOutcome};

/// Host-owned stream of ordered, polite updates for one viewport.
#[derive(Debug, Default)]
pub struct Queue {
    pending: VecDeque<String>,
    current: Option<String>,
    frame: Option<u64>,
    sequence: u64,
    toast: Toast,
}

impl Queue {
    /// Returns true when no message is visible or waiting.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.current.is_none() && self.pending.is_empty()
    }

    /// Appends a localised event, including a distinct occurrence with identical text.
    pub fn push(&mut self, message: impl Into<String>) {
        self.pending.push_back(message.into());
    }

    /// Presents one new event per frame, keeping the last live node stable when idle.
    /// Call in a persistent visible region with the same ID each frame.
    pub fn show(&mut self, ui: &mut Ui, id: Id) -> Option<Response> {
        self.advance(ui);
        if !self.pending.is_empty() {
            ui.ctx().request_repaint();
        }
        self.current
            .as_deref()
            .map(|message| super::show(ui, id.with(self.sequence), message))
    }

    /// Moves focus to the current toast's close action when it is next shown.
    pub fn focus_toast(&mut self) {
        if !self.is_empty() {
            self.toast.focus = true;
        }
    }

    /// Shows one dismissible toast at the lower right, pausing its timeout during hover or focus.
    /// Use a separate queue for passive [`Self::show`] updates and a stable ID for this view.
    pub fn show_toast(
        &mut self,
        ui: &Ui,
        id: Id,
        close: &str,
        timeout: Duration,
    ) -> Option<ToastOutcome> {
        if self.current.is_none() {
            self.advance(ui);
        }
        let text = self.current.as_deref()?;
        let outcome = self
            .toast
            .show(ui, id.with(self.sequence), text, close, timeout);
        if outcome != ToastOutcome::Visible {
            self.frame = Some(ui.ctx().cumulative_frame_nr());
            self.current = None;
            self.toast = Toast::default();
            ui.ctx().request_repaint();
        }
        Some(outcome)
    }

    fn advance(&mut self, ui: &Ui) {
        let frame = ui.ctx().cumulative_frame_nr();
        if self.frame != Some(frame)
            && let Some(message) = self.pending.pop_front()
        {
            self.frame = Some(frame);
            self.sequence = self.sequence.wrapping_add(1);
            self.current = Some(message);
        }
    }
}
