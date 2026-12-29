use crate::{Action, inputs::Setting};
use egui::{Id, Ui, accesskit::Toggled};

/// Independent target activated within a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowEvent {
    /// Request a new expansion state.
    Expand(bool),
    /// Select this item.
    Select,
    /// Request a new check state.
    Mark(bool),
    /// Run the adjacent host action.
    Action,
}

/// A named selection with optional disclosure, marking and command targets.
#[derive(Clone, Copy)]
#[must_use]
pub struct Row<'a> {
    id: Id,
    label: &'a str,
    branch: Option<(&'a str, bool)>,
    mark: Option<(&'a str, Toggled)>,
    action: Option<&'a str>,
    depth: u16,
}
impl<'a> Row<'a> {
    /// Keys identify objects independently of their current positions.
    pub const fn new(id: Id, label: &'a str) -> Self {
        Self {
            id,
            label,
            branch: None,
            mark: None,
            action: None,
            depth: 0,
        }
    }
    /// Indents visible nodes using the current style.
    pub const fn depth(mut self, depth: u16) -> Self {
        self.depth = depth;
        self
    }
    /// Adds an independent disclosure control.
    pub const fn branch(mut self, name: &'a str, expanded: bool) -> Self {
        self.branch = Some((name, expanded));
        self
    }
    /// Adds a binary or mixed marker.
    pub const fn mark(mut self, name: &'a str, state: Toggled) -> Self {
        self.mark = Some((name, state));
        self
    }
    /// Adds an independently focusable command.
    pub const fn action(mut self, name: &'a str) -> Self {
        self.action = Some(name);
        self
    }
    /// Requests a single action without changing the host's selection.
    pub fn show(self, ui: &mut Ui, selected: bool) -> Option<RowEvent> {
        super::row(ui, self.id, selected, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut event = None;
                ui.add_space(
                    (f32::from(self.depth) * ui.spacing().indent).min(ui.available_width() * 0.5),
                );
                if let Some((name, open)) = self.branch {
                    let response = ui.add(
                        Action::toolbar(self.id.with("disclose"), if open { "-" } else { "+" })
                            .accessible_name(name),
                    );
                    ui.ctx()
                        .accesskit_node_builder(response.id, |node| node.set_expanded(open));
                    if response.clicked() {
                        event = Some(RowEvent::Expand(!open));
                    }
                }
                if ui
                    .add(Action::toggle(self.id.with("select"), self.label, selected))
                    .clicked()
                {
                    event = Some(RowEvent::Select);
                }
                if let Some((name, mark)) = self.mark
                    && let Some(value) = Setting::new(self.id.with("mark"), name).check(ui, mark)
                {
                    event = Some(RowEvent::Mark(value));
                }
                if let Some(label) = self.action
                    && ui
                        .add(Action::toolbar(self.id.with("action"), label))
                        .clicked()
                {
                    event = Some(RowEvent::Action);
                }
                event
            })
            .inner
        })
        .inner
    }
}
