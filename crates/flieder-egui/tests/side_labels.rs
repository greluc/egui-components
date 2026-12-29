//! Labels move above their controls when the available width runs out.
use egui::accesskit::Role;
use egui::{Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Choice, Choices, ShortcutField};

#[test]
fn side_labels_wrap_and_mixed_values_never_become_options() {
    for width in [180.0, 460.0] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(width, 360.0))
            .build_ui(|ui| {
                let keys =
                    ShortcutField::new(Id::unique("keys"), "Shortcut keys", "Record").side_label();
                assert!(keys.show(ui, "F8", Ok::<_, ()>).is_none(), "no shortcut");
                let items = [Choice::new(1, "First"), Choice::new(2, "Next")];
                let out = Choices::new(Id::unique("mixed"), "Selected view", &items)
                    .side_label()
                    .combo_response(ui, None, "Gemischt");
                assert!(out.confirmed.is_none(), "no implicit selection");
            });
        for (role, name) in [
            (Role::Button, "Shortcut keys"),
            (Role::ComboBox, "Selected view"),
        ] {
            let field = host.get_by_role_and_label(role, name).rect();
            let caption = host.get_by_role_and_label(Role::Label, name).rect();
            assert_eq!(
                caption.right() <= field.left(),
                width > 300.0,
                "adaptive label {name}"
            );
            assert!(field.right() <= width, "in viewport");
        }
        host.get_by_role(Role::ComboBox).click();
        host.run();
        assert_eq!(
            host.query_all_by_role(Role::ListBoxOption).count(),
            2,
            "no mixed entry"
        );
        host.key_press(Key::Escape);
        host.run();
        assert_eq!(
            host.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .value(),
            Some("Gemischt"),
            "cancel"
        );
    }
}
