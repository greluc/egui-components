//! Accessible modal previews in a narrow host.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::{Action, Motion, appearance, dialog};

fn preview(ui: &mut Ui, state: &mut (Mode, bool)) {
    let (mode, open) = state;
    let palette = appearance::brand(ui.style_mut(), *mode, Density::Touch, Motion::Reduced);
    let button = ui.add(Action::primary(Id::unique("opener"), "Vorschau", &palette));
    *open |= button.clicked();
    *open = dialog::preview(ui, &button, *open, "Entwurf prüfen", "Schließen", |ui| {
        ui.label("Ein langer Text für die Druckvorschau der nächsten Verbindung.");
    });
}

#[test]
fn preview_moves_focus_and_returns_it_on_escape_or_click() {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size(egui::vec2(320.0, 480.0))
            .with_pixels_per_point(1.5)
            .build_ui_state(preview, (mode, false));
        host.key_press(Key::Tab);
        host.run();
        host.key_press(Key::Enter);
        host.run();
        let popup = host.get_by_role_and_label(Role::Dialog, "Entwurf prüfen");
        assert!(popup.accesskit_node().data().is_modal(), "{mode:?} modal");
        let close = host.get_by_role_and_label(Role::Button, "Schließen");
        assert!(close.is_focused(), "{mode:?} focus enters preview");
        assert!(close.rect().height() >= 48.0, "{mode:?} tap target");
        assert!(close.rect().right() <= 320.0, "{mode:?} fits width");
        host.key_press(Key::Tab);
        host.run();
        assert!(
            host.get_by_label("Schließen").is_focused(),
            "{mode:?} tab remains in a single-action preview"
        );
        host.key_press(Key::Escape);
        host.run();
        assert!(!host.state().1, "{mode:?} escape dismisses");
        assert!(
            host.get_by_label("Vorschau").is_focused(),
            "{mode:?} focus returns"
        );
        host.get_by_label("Vorschau").click();
        host.run();
        host.get_by_label("Schließen").click();
        host.run();
        assert!(!host.state().1, "{mode:?} pointer dismisses");
    }
}
