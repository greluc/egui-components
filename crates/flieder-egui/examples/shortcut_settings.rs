//! Navigate pages, filter commands and record a validated shortcut.

use egui::accesskit::Role;
use egui::{Id, Key, KeyboardShortcut, Label, Modifiers, Sense, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Choice, Choices, ShortcutEvent, ShortcutField};
use flieder_egui::{Field, Motion, SearchEvent, appearance};

#[derive(Default)]
struct Preferences {
    page: u8,
    query: String,
    binding: Option<KeyboardShortcut>,
    error: Option<&'static str>,
}

const fn validate(keys: KeyboardShortcut) -> Result<KeyboardShortcut, &'static str> {
    if keys.modifiers.command {
        Ok(keys)
    } else {
        Err("Include the primary command modifier.")
    }
}

fn shortcuts(ui: &mut Ui, state: &mut Preferences) {
    let matches = |query: &str| "save".starts_with(&query.to_lowercase());
    let count = if matches(&state.query) {
        "One command"
    } else {
        "No commands"
    };
    let event = Field::search_with_results(
        ui,
        Id::unique("filter"),
        "Filter",
        &mut state.query,
        "Clear",
        count,
    );
    if !matches(&state.query) {
        return;
    }
    let result = ui.add(Label::new("Save").sense(Sense::focusable_noninteractive()));
    if event == Some(SearchEvent::EnterResults) {
        result.request_focus();
    }
    let value = state.binding.map_or_else(
        || "Unassigned".to_owned(),
        |keys| ui.ctx().format_shortcut(&keys),
    );
    let field = ShortcutField::new(Id::unique("save-key"), "Save shortcut", "Press new keys")
        .with_error(state.error);
    if let Some(decision) = field.show(ui, &value, validate) {
        state.error = None;
        match decision {
            ShortcutEvent::Recorded(keys) => state.binding = Some(keys),
            ShortcutEvent::Cleared => state.binding = None,
            ShortcutEvent::Rejected(message) => state.error = Some(message),
            _ => {}
        }
    }
}

fn settings(ui: &mut Ui, state: &mut Preferences) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    let options = [Choice::new(0, "General"), Choice::new(1, "Shortcuts")];
    let pages = Choices::new(Id::unique("pages"), "Settings", &options);
    if let Some(next) = pages.pages(ui, state.page, 280.0, |ui| {
        if state.page == 1 {
            shortcuts(ui, state);
        } else {
            ui.label("Preferences");
        }
    }) {
        state.page = next;
    }
}

fn main() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(settings, Preferences::default());
    for key in [Key::Tab, Key::ArrowDown, Key::Tab] {
        host.key_press(key);
        host.run();
    }
    host.get_by_role(Role::SearchInput).type_text("sa");
    host.run();
    for key in [Key::ArrowDown, Key::Tab, Key::Enter] {
        host.key_press(key);
        host.run();
    }
    host.key_press_modifiers(Modifiers::COMMAND, Key::S);
    host.run();
    assert_eq!(
        host.state().binding,
        Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::S)),
        "accepted command"
    );
}
