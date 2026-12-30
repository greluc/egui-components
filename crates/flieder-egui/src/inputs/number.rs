use std::error::Error;
use std::fmt::{self, Display, Formatter};

use egui::accesskit::{Node, Role};
use egui::{Align2, Id, InnerResponse, Key, Response, Ui};

use super::{Edit, EditEvent, EditorTarget, InvalidScale, Scale, edit, increments};
use crate::LabelPosition;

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
    /// Remove the value from a clearable field.
    Cleared,
    /// Display a localised correction and keep the typed value.
    Invalid(NumberError),
    /// Clear the correction without changing the saved value.
    Revert,
}

#[derive(Clone, Copy, Debug)]
enum Steps {
    Plain,
    Unbounded(f64),
    Bounded(Scale),
}

/// A right-aligned, typed number field with a host-localised unit.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Number<'label> {
    edit: Edit<'label>,
    steps: Steps,
    placeholder: &'label str,
    clearable: bool,
}

impl<'label> Number<'label> {
    /// Builds a bounded number field without a drag gesture.
    pub const fn new(id: Id, label: &'label str, scale: Scale) -> Self {
        Self {
            steps: Steps::Bounded(scale),
            ..Self::unbounded(id, label)
        }
    }

    /// Accepts any finite host-parsed value without spin controls.
    pub const fn unbounded(id: Id, label: &'label str) -> Self {
        Self {
            edit: Edit::new(id, label),
            steps: Steps::Plain,
            placeholder: "",
            clearable: false,
        }
    }

    /// Builds an unbounded spin button with ten steps per page.
    ///
    /// # Errors
    /// Returns an error if the step is non-positive or not finite.
    pub const fn try_stepped(id: Id, label: &'label str, step: f64) -> Result<Self, InvalidScale> {
        if !step.is_finite() || step <= 0.0 {
            return Err(InvalidScale);
        }
        Ok(Self {
            steps: Steps::Unbounded(step),
            ..Self::unbounded(id, label)
        })
    }

    /// Places the caption beside the field when both fit on one line.
    pub const fn side_label(self) -> Self {
        self.label_position(LabelPosition::Beside)
    }

    /// Shares a caption layout with other controls in the same form.
    pub const fn label_position(mut self, position: LabelPosition) -> Self {
        self.edit = self.edit.label_position(position);
        self
    }

    /// Returns the stable target of the native number editor.
    #[must_use]
    pub fn target(self) -> EditorTarget {
        self.edit.target()
    }

    /// Places a non-editable unit beside the draft. Parse and format the number alone.
    pub fn unit(mut self, unit: &'label str) -> Self {
        self.edit.suffix = (!unit.is_empty()).then_some(unit);
        self
    }

    /// Displays a selectable, immutable value, using the placeholder for a missing measurement.
    pub fn read_only(
        self,
        ui: &mut Ui,
        value: impl Into<Option<f64>>,
        format: impl FnOnce(f64) -> String,
    ) -> Response {
        let value = value.into().filter(|n| n.is_finite());
        let text = value.map_or_default(format);
        let response = self.edit.draw(
            ui,
            &mut text.as_str(),
            Align2::RIGHT_CENTER,
            self.placeholder,
        );
        if let Steps::Unbounded(step) = self.steps {
            increments::expose_unbounded(ui, &response, step, None);
        }
        self.expose(ui, &response, value, &text);
        ui.ctx()
            .accesskit_node_builder(response.id, Node::set_read_only);
        response
    }

    fn expose(self, ui: &Ui, response: &Response, value: Option<f64>, text: &str) {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            if let Some(number) = value.filter(|n| n.is_finite()) {
                node.set_numeric_value(number);
                if let Some(unit) = self.edit.suffix {
                    node.set_value(format!("{text} {unit}"));
                } else {
                    node.set_value(text);
                }
            } else {
                node.set_value(self.placeholder);
            }
        });
    }

    /// Supplies the visible and accessible text for an absent or mixed value.
    pub const fn placeholder(mut self, text: &'label str) -> Self {
        self.placeholder = text;
        self
    }

    /// Permits an explicitly emptied draft to return [`NumberEvent::Cleared`].
    pub const fn clearable(mut self) -> Self {
        self.clearable = true;
        self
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
    /// Initialise the draft with the formatted value, excluding any separate unit.
    #[must_use]
    pub fn show(
        self,
        ui: &mut Ui,
        draft: &mut String,
        value: f64,
        parse: impl Fn(&str) -> Option<f64>,
        format: impl Fn(f64) -> String,
    ) -> Option<NumberEvent> {
        self.show_optional(ui, draft, Some(value), parse, format)
    }

    /// Edits an optional number without assigning an implicit starting value.
    /// Start with an empty draft for `None` and use [`Self::placeholder`] to describe it.
    #[must_use]
    pub fn show_optional(
        self,
        ui: &mut Ui,
        draft: &mut String,
        value: Option<f64>,
        parse: impl Fn(&str) -> Option<f64>,
        format: impl Fn(f64) -> String,
    ) -> Option<NumberEvent> {
        self.show_response(ui, draft, value, parse, format).inner
    }

    /// Returns the focusable editor and an optional decision for a required or optional value.
    #[must_use]
    pub fn show_response(
        self,
        ui: &mut Ui,
        draft: &mut String,
        value: impl Into<Option<f64>>,
        parse: impl Fn(&str) -> Option<f64>,
        format: impl Fn(f64) -> String,
    ) -> InnerResponse<Option<NumberEvent>> {
        let value = match self.steps {
            Steps::Bounded(scale) => value.into().map(|number| scale.bound(number)),
            Steps::Plain | Steps::Unbounded(_) => value.into().filter(|n| n.is_finite()),
        };
        let placeholder = if value.is_none() {
            self.placeholder
        } else {
            ""
        };
        let response = self.edit.draw(ui, draft, Align2::RIGHT_CENTER, placeholder);
        match self.steps {
            Steps::Bounded(scale) => {
                let visible = if draft.is_empty() {
                    placeholder
                } else {
                    draft.as_str()
                };
                scale.expose(ui, &response, Role::SpinButton, value, visible);
            }
            Steps::Unbounded(step) => increments::expose_unbounded(ui, &response, step, value),
            Steps::Plain => {}
        }
        let inner = self.decide(ui, &response, draft, value, parse, format);
        InnerResponse { response, inner }
    }

    fn decide(
        self,
        ui: &Ui,
        response: &Response,
        draft: &mut String,
        value: Option<f64>,
        parse: impl Fn(&str) -> Option<f64>,
        format: impl Fn(f64) -> String,
    ) -> Option<NumberEvent> {
        let text = value.map_or_default(&format);
        if self.edit.suffix.is_some() || !matches!(self.steps, Steps::Bounded(_)) {
            self.expose(ui, response, value, &text);
        }
        let typed = || parse(draft).filter(|number| number.is_finite());
        let changed = *draft != text || explicit_clear(ui, response, value, draft);
        let decision = edit::decision(ui, response, true, changed);
        if decision.is_some() {
            ui.data_mut(|data| data.remove::<bool>(response.id.with("clear")));
        }
        let next = match decision {
            Some(EditEvent::Revert) => {
                *draft = text;
                ui.ctx().request_repaint();
                return Some(NumberEvent::Revert);
            }
            Some(EditEvent::Commit) => {
                if draft.trim().is_empty() {
                    if self.clearable {
                        draft.clear();
                        ui.ctx().request_repaint();
                        return Some(NumberEvent::Cleared);
                    }
                    return Some(invalid(ui, NumberError::Empty));
                }
                let Some(parsed) = typed() else {
                    return Some(invalid(ui, NumberError::Invalid));
                };
                if let Steps::Bounded(scale) = self.steps
                    && !(scale.start..=scale.end).contains(&parsed)
                {
                    return Some(invalid(ui, NumberError::Outside));
                }
                parsed
            }
            None => {
                let origin = || {
                    if *draft == text {
                        value
                    } else {
                        typed().or(value)
                    }
                };
                match self.steps {
                    Steps::Plain => return None,
                    Steps::Bounded(scale) => {
                        scale.adjustment(ui, response, Role::SpinButton, origin)?
                    }
                    Steps::Unbounded(step) => {
                        increments::unbounded_adjustment(ui, response, step, origin)?
                    }
                }
            }
        };
        *draft = format(next);
        ui.ctx().request_repaint();
        Some(NumberEvent::Commit(next))
    }
}

fn explicit_clear(ui: &Ui, response: &Response, value: Option<f64>, draft: &str) -> bool {
    if value.is_some() || !draft.is_empty() || !response.enabled() {
        return false;
    }
    let key = response.id.with("clear");
    let deleted = response.changed()
        || (response.has_focus()
            && ui.input(|input| {
                input.key_pressed(Key::Delete) || input.key_pressed(Key::Backspace)
            }));
    ui.data_mut(|data| {
        if deleted {
            data.insert_temp(key, true);
        }
        data.get_temp::<bool>(key).unwrap_or_default()
    })
}

fn invalid(ui: &Ui, error: NumberError) -> NumberEvent {
    crate::dialog::FormPass::block(ui);
    NumberEvent::Invalid(error)
}
