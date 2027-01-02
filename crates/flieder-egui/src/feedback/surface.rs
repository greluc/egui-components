use super::{Fact, Tone};
use crate::{Action, ViewTheme, reading};
use egui::{Frame, Id, RichText, TextStyle, Ui};

fn heading(ui: &mut Ui, title: &str, tone: Tone, symbol: Option<&str>) {
    let text = RichText::new(title).color(tone.ink(ui));
    if let Some(symbol) = symbol {
        ui.label(symbol);
    } else if tone == Tone::Error
        && let Some(marker) = ViewTheme::error_marker(ui)
    {
        ViewTheme::with_error_symbol(ui, marker, &TextStyle::Heading, |ui| {
            reading::heading(ui, text)
        });
        return;
    }
    reading::heading(ui, text);
}

/// Meaning of a placeholder or drop area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Waiting for input.
    Idle,
    /// Accepts the offered item.
    Ready,
    /// A completed search is empty.
    Empty,
    /// Waiting for results.
    Loading,
    /// An operation failed.
    Failed,
}
/// Named placeholder with a keyboard alternative to dropping an item.
#[must_use]
pub struct Surface<'a> {
    id: Id,
    phase: Phase,
    title: &'a str,
    description: &'a str,
    action: Option<&'a str>,
    symbol: Option<&'a str>,
}
impl<'a> Surface<'a> {
    /// The translated title describes the state without relying on colour.
    pub const fn new(id: Id, phase: Phase, title: &'a str, description: &'a str) -> Self {
        Self {
            id,
            phase,
            title,
            description,
            action: None,
            symbol: None,
        }
    }
    /// Adds a host command.
    pub const fn action(mut self, label: &'a str) -> Self {
        self.action = Some(label);
        self
    }
    /// Adds a decorative text symbol to the title.
    pub const fn symbol(mut self, glyph: &'a str) -> Self {
        self.symbol = Some(glyph);
        self
    }
    /// Reports activation without reading the clipboard or dropped files.
    #[must_use]
    pub fn show(self, ui: &mut Ui) -> bool {
        let tone = match self.phase {
            Phase::Ready => Tone::Strong,
            Phase::Failed => Tone::Error,
            Phase::Idle | Phase::Empty | Phase::Loading => Tone::Normal,
        };
        let mut frame = Frame::group(ui.style());
        if self.phase == Phase::Ready {
            frame.stroke = ui.visuals().selection.stroke;
        }
        frame
            .show(ui, |ui| {
                heading(ui, self.title, tone, self.symbol);
                if self.phase == Phase::Loading {
                    crate::status::show(ui, self.id.with("loading"), self.description);
                } else {
                    ui.label(self.description);
                }
                self.action
                    .is_some_and(|label| ui.add(Action::new(self.id, label)).clicked())
            })
            .inner
    }
}

/// Outcome supplied by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultState {
    /// Fully completed.
    Complete,
    /// Some requested items are missing.
    Partial,
    /// Stopped by request.
    Cancelled,
    /// No usable result.
    Failed,
}
/// Command selected in a result summary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SummaryEvent {
    /// Invoke the summary's primary action.
    Action,
    /// Inspect a particular fact.
    Detail(Id),
}

/// Summary with a fixed action outside a separately scrolling detail region.
#[must_use]
pub struct Summary<'a> {
    id: Id,
    result: ResultState,
    title: &'a str,
    details: Option<&'a str>,
}
impl<'a> Summary<'a> {
    /// The heading must describe the outcome in the host language.
    pub const fn new(id: Id, result: ResultState, title: &'a str) -> Self {
        Self {
            id,
            result,
            title,
            details: None,
        }
    }
    /// Makes detail generation conditional on expansion.
    pub const fn collapsible(mut self, name: &'a str) -> Self {
        self.details = Some(name);
        self
    }
    /// Supply an action only when the result supports it. Use a virtual report for details.
    #[must_use]
    pub fn show(
        self,
        ui: &mut Ui,
        facts: &[Fact<'_>],
        action: Option<&str>,
        details: impl FnOnce(&mut Ui),
    ) -> Option<SummaryEvent> {
        let tone = match self.result {
            ResultState::Complete => Tone::Strong,
            ResultState::Partial => Tone::Warning,
            ResultState::Cancelled => Tone::Normal,
            ResultState::Failed => Tone::Error,
        };
        heading(ui, self.title, tone, None);
        let clicked =
            action.is_some_and(|name| ui.add(Action::new(self.id.with("target"), name)).clicked());
        let detail = Fact::group(ui, self.id, facts);
        if let Some(name) = self.details {
            egui::CollapsingHeader::new(name)
                .id_salt(self.id.with("more"))
                .show(ui, details);
        } else {
            details(ui);
        }
        if clicked {
            Some(SummaryEvent::Action)
        } else {
            detail.map(SummaryEvent::Detail)
        }
    }
}
