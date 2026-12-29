use std::error::Error;
use std::fmt::{self, Display, Formatter};

use egui::accesskit::Role;
use egui::{Align2, Id, Ui};

use super::{Edit, EditEvent, Scale, edit};

/// Why an explicit numeric submission did not yield an accepted value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum NumberError {
    /// The host can decide whether to clear a nullable value.
    Empty,
    /// The host parser could not produce a finite value.
    Invalid,
    /// The value lies outside the permitted interval.
    Outside,
}

impl Display for NumberError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Empty => "No value supplied",
            Self::Invalid => "Unreadable number",
            Self::Outside => "Number outside the permitted interval",
        })
    }
}

impl Error for NumberError {}

/// The result of an explicit decision about a numeric draft.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum NumberEvent {
    /// Accept the number as a change in the host's numeric unit.
    Commit(f64),
    /// Display a localised correction and keep the typed value.
    Invalid(NumberError),
    /// Clear the correction without changing the saved value.
    Revert,
}

/// A right-aligned, typed number field with a host-localised unit.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Number<'label> {
    edit: Edit<'label>,
    scale: Scale,
}

impl<'label> Number<'label> {
    /// Builds a bounded number field without a drag gesture.
    pub const fn new(id: Id, label: &'label str, scale: Scale) -> Self {
        Self {
            edit: Edit::new(id, label),
            scale,
        }
    }

    /// Describes the expected format or measurement.
    pub const fn hint(mut self, hint: &'label str) -> Self {
        self.edit = self.edit.hint(hint);
        self
    }

    /// Links the host's localised validation message.
    pub const fn error(mut self, message: Option<&'label str>) -> Self {
        self.edit = self.edit.error(message);
        self
    }

    /// Returns a parsed submission or an adjustment and keeps an invalid draft intact.
    /// Initialise the draft with the formatted value, including any unit.
    #[must_use]
    pub fn show(
        self,
        ui: &mut Ui,
        draft: &mut String,
        value: f64,
        parse: impl Fn(&str) -> Option<f64>,
        format: impl Fn(f64) -> String,
    ) -> Option<NumberEvent> {
        let value = self.scale.bound(value);
        let text = format(value);
        let response = self.edit.draw(ui, draft, Align2::RIGHT_CENTER);
        let role = Role::SpinButton;
        self.scale.expose(ui, &response, role, value, &text);
        let typed = || parse(draft).filter(|number| number.is_finite());
        let next = match edit::decision(ui, &response, true, *draft != text) {
            Some(EditEvent::Revert) => {
                *draft = text;
                ui.ctx().request_repaint();
                return Some(NumberEvent::Revert);
            }
            Some(EditEvent::Commit) => {
                if draft.trim().is_empty() {
                    return Some(NumberEvent::Invalid(NumberError::Empty));
                }
                let Some(parsed) = typed() else {
                    return Some(NumberEvent::Invalid(NumberError::Invalid));
                };
                if !(self.scale.start..=self.scale.end).contains(&parsed) {
                    return Some(NumberEvent::Invalid(NumberError::Outside));
                }
                parsed
            }
            None => self.scale.adjustment(ui, &response, role, || {
                if *draft == text {
                    value
                } else {
                    typed().unwrap_or(value)
                }
            })?,
        };
        *draft = format(next);
        ui.ctx().request_repaint();
        Some(NumberEvent::Commit(next))
    }
}
