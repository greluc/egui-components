use egui::accesskit;
use egui::os::OperatingSystem;
use egui::{Event, Key, KeyboardShortcut, Modifiers, PointerButton, Response, TouchPhase, Ui};

use crate::Action;

impl Action<'_> {
    /// Fires on each deliberate down event or assistive click, without waiting for release.
    /// Draw on an unobstructed layer and handle the returned count once per pass.
    #[must_use]
    pub fn on_press(self, ui: &mut Ui) -> usize {
        let response = ui.add(self);
        first_presses(ui, &response)
    }

    /// Shows a cancellable action with an exact, localised keyboard shortcut.
    /// Bind each shortcut to one visible command in the current scope.
    #[must_use]
    pub fn command(self, ui: &mut Ui, shortcut: KeyboardShortcut, caption: &str) -> bool {
        let response = ui.add(self).on_hover_text(caption);
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_keyboard_shortcut(caption));
        if !interactive(ui, &response) {
            return false;
        }
        Self::take_shortcut(ui, shortcut) || response.clicked()
    }

    pub(crate) fn take_cancel(ui: &Ui) -> bool {
        Self::take_escape(ui)
            || (ui.ctx().os() == OperatingSystem::Mac
                && Self::take_shortcut(ui, KeyboardShortcut::new(Modifiers::COMMAND, Key::Period)))
    }

    pub(crate) fn take_escape(ui: &Ui) -> bool {
        Self::take_shortcut(ui, KeyboardShortcut::new(Modifiers::NONE, Key::Escape))
    }

    pub(crate) fn take_shortcut(ui: &Ui, shortcut: KeyboardShortcut) -> bool {
        ui.input_mut(|input| {
            let Some(index) = input.events.iter().position(|event| matches!(event,
                Event::Key { key, pressed: true, repeat: false, modifiers, .. }
                    if *key == shortcut.logical_key && modifiers.matches_exact(shortcut.modifiers)
            )) else {
                return false;
            };
            input.events.remove(index);
            true
        })
    }
}

fn interactive(ui: &Ui, response: &Response) -> bool {
    response.enabled()
        && ui.input(|input| input.focused)
        && ui.memory(|memory| memory.allows_interaction(response.layer_id))
}

/// Counts immediate activations of an explicitly chosen, visible custom control.
/// Use this instead of handling release clicks on the same response.
#[must_use]
pub fn first_presses(ui: &Ui, response: &Response) -> usize {
    if !interactive(ui, response) || !ui.is_rect_visible(response.interact_rect) {
        return 0;
    }
    let focused = response.has_focus();
    let target = response.interact_rect;
    let layer = response.layer_id;
    let transform = ui
        .ctx()
        .layer_transform_from_global(layer)
        .unwrap_or_default();
    let (contacts, activations) = ui.input(|input| {
        let mut activations = input.num_accesskit_action_requests(response.id, accesskit::Action::Click);
        let mut contacts = Vec::new();
        for event in &input.events {
            if let Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. }
                | Event::Touch { pos, phase: TouchPhase::Start, .. } = event
                && target.contains(transform * *pos)
            {
                contacts.push((*pos, matches!(event, Event::Touch { .. })));
            } else if focused && matches!(event,
                Event::Key { key: Key::Space | Key::Enter, pressed: true, repeat: false, modifiers, .. }
                if *modifiers == Modifiers::NONE)
            {
                activations += 1;
            }
        }
        (contacts, activations)
    });
    let mut pointers = Vec::new();
    let mut fingers = Vec::new();
    for (pos, touch) in contacts {
        if ui.ctx().layer_id_at(pos) == Some(layer) {
            if touch {
                fingers.push(pos);
            } else {
                pointers.push(pos);
            }
        }
    }
    // A touch contact can also arrive as a primary pointer event in the same pass.
    for pos in &fingers {
        if let Some(index) = pointers.iter().position(|pointer| pointer == pos) {
            pointers.swap_remove(index);
        }
    }
    let count = activations + fingers.len() + pointers.len();
    if count > 0 {
        response.request_focus();
    }
    count
}
