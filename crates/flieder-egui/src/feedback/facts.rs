use super::Tone;
use crate::Action;
use egui::{Id, Label, RichText, Ui};

/// A value with its own unit and optional detail command.
#[derive(Clone, Copy)]
#[must_use]
pub struct Fact<'a> {
    label: &'a str,
    value: &'a str,
    unit: &'a str,
    tone: Tone,
    detail: Option<(Id, &'a str)>,
}
impl<'a> Fact<'a> {
    /// Uses the host's formatted representation including zero or missing values.
    pub const fn new(label: &'a str, value: &'a str) -> Self {
        Self {
            label,
            value,
            unit: "",
            tone: Tone::Normal,
            detail: None,
        }
    }
    /// Adds a unit to the displayed and spoken value.
    pub const fn unit(mut self, unit: &'a str) -> Self {
        self.unit = unit;
        self
    }
    /// Sets the emphasis.
    pub const fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Supplies an optional action and stable key.
    pub const fn detail(mut self, id: Id, caption: &'a str) -> Self {
        self.detail = Some((id, caption));
        self
    }
    /// Uses equal-width tracks, wrapping to a column as space contracts.
    #[must_use]
    pub fn group(ui: &mut Ui, id: Id, items: &[Self]) -> Option<Id> {
        let mut event = None;
        if items.is_empty() {
            return None;
        }
        let minimum = ui.spacing().interact_size.x * 3.0;
        let cols = crate::design::Viewport::columns(
            ui.available_width(),
            minimum,
            ui.spacing().item_spacing.x,
            items.len(),
        )
        .max(1);
        ui.push_id(id, |ui| {
            for row in items.chunks(cols) {
                ui.columns(cols, |columns| {
                    for (ui, item) in columns.iter_mut().zip(row) {
                        if let Some((key, label)) = item.detail
                            && ui.add(Action::toolbar(key, label)).clicked()
                        {
                            event = Some(key);
                        }
                        let value = format!("{} {}", item.value, item.unit);
                        let label = ui.add(
                            Label::new(
                                RichText::new(format!("{} {}", item.label, value.trim_end()))
                                    .color(item.tone.ink(ui)),
                            )
                            .wrap()
                            .selectable(false),
                        );
                        ui.ctx().accesskit_node_builder(label.id, |node| {
                            node.set_value(value.trim_end());
                        });
                    }
                });
            }
        });
        event
    }
}

/// Requests that leave copying and navigation under host control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyEvent<'a> {
    /// Explicitly approved copy payload.
    Copy(&'a str),
    /// Follow the property's reference.
    Follow,
    /// Inspect the source of the value.
    Source,
}
/// A wrapping label and value with optional independent commands.
#[must_use]
pub struct Property<'a> {
    id: Id,
    label: &'a str,
    value: &'a str,
    unit: &'a str,
    commands: [Option<(&'a str, PropertyEvent<'a>)>; 3],
}
impl<'a> Property<'a> {
    /// Uses a translated fallback for missing values.
    pub fn new(id: Id, label: &'a str, value: Option<&'a str>, empty: &'a str) -> Self {
        Self {
            id,
            label,
            value: value.unwrap_or(empty),
            unit: "",
            commands: [None; 3],
        }
    }
    /// Supplies a unit without changing the copy payload.
    pub const fn unit(mut self, value: &'a str) -> Self {
        self.unit = value;
        self
    }
    /// Enables copying without exposing the payload as a tooltip.
    pub const fn copy(mut self, label: &'a str, text: &'a str) -> Self {
        self.commands[0] = Some((label, PropertyEvent::Copy(text)));
        self
    }
    /// Adds a navigation request.
    pub const fn link(mut self, label: &'a str) -> Self {
        self.commands[1] = Some((label, PropertyEvent::Follow));
        self
    }
    /// Adds a provenance request.
    pub const fn source(mut self, label: &'a str) -> Self {
        self.commands[2] = Some((label, PropertyEvent::Source));
        self
    }
    /// Stacks the label over long values and reports one activated command.
    #[must_use]
    pub fn show(self, ui: &mut Ui) -> Option<PropertyEvent<'a>> {
        ui.push_id(self.id, |ui| {
            let value = format!("{} {}", self.value, self.unit);
            ui.horizontal_wrapped(|ui| {
                ui.strong(self.label);
                let font = egui::TextStyle::Body.resolve(ui.style());
                if ui
                    .painter()
                    .layout_no_wrap(value.clone(), font, ui.visuals().text_color())
                    .size()
                    .x
                    > ui.available_size_before_wrap().x
                {
                    ui.end_row();
                }
                ui.add(Label::new(value.trim_end()).wrap());
            });
            let mut out = None;
            if self.commands.iter().any(Option::is_some) {
                ui.horizontal_wrapped(|ui| {
                    for (slot, command) in self.commands.into_iter().enumerate() {
                        if let Some((label, event)) = command
                            && ui.add(Action::flat(self.id.with(slot), label)).clicked()
                        {
                            out = Some(event);
                        }
                    }
                });
            }
            out
        })
        .inner
    }
}
