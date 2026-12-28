//! Native egui families under the greluc style.

use egui::accesskit::{Role, Toggled};
use egui::{
    CollapsingHeader, ComboBox, DragValue, Grid, Id, Key, ScrollArea, Style, TextEdit, Ui, Visuals,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::{Action, Density, Field, Motion, appearance};

#[derive(Default)]
struct Editor {
    mode: Mode,
    checked: bool,
    choice: u8,
    copies: u8,
    notes: String,
}

fn controls(ui: &mut Ui, state: &mut Editor) {
    let palette = appearance::brand(ui.style_mut(), state.mode, Density::Touch, Motion::Reduced);
    ScrollArea::vertical().id_salt("proof").show(ui, |ui| {
        ui.heading("Proof");
        ui.checkbox(&mut state.checked, "Include notes");
        ui.radio_value(&mut state.choice, 1, "First page");
        ui.radio_value(&mut state.choice, 2, "All pages");
        ui.add(Field::new(
            Id::unique("copies"),
            "Copies",
            DragValue::new(&mut state.copies).range(1..=8),
        ));
        ComboBox::new("paper", "Paper")
            .selected_text("A4")
            .show_ui(ui, |ui| {
                ui.label("210 × 297 mm");
            });
        let input = TextEdit::multiline(&mut state.notes)
            .desired_rows(2)
            .desired_width(f32::INFINITY);
        ui.add(Field::new(Id::unique("notes"), "Notes", input));
        ui.separator();
        CollapsingHeader::new("Details")
            .id_salt("details")
            .show(ui, |ui| {
                Grid::new("metadata").striped(true).show(ui, |ui| {
                    ui.strong("Revision");
                    ui.code("B");
                    ui.end_row();
                });
            });
        ui.add_enabled(
            state.checked,
            Action::primary(Id::unique("save"), "Save", &palette),
        );
    });
}

#[test]
fn interactive_roles_and_targets_hold_in_every_mode() {
    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size(egui::vec2(320.0, 900.0))
            .with_pixels_per_point(1.5)
            .with_context_setup(appearance::install)
            .build_ui_state(
                controls,
                Editor {
                    mode,
                    copies: 1,
                    ..Editor::default()
                },
            );
        let save = host.get_by_role_and_label(Role::Button, "Save");
        assert!(
            save.accesskit_node().is_disabled(),
            "{mode:?} disabled command"
        );
        for (role, label) in [
            (Role::CheckBox, "Include notes"),
            (Role::RadioButton, "First page"),
            (Role::SpinButton, "Copies"),
            (Role::ComboBox, "Paper"),
            (Role::MultilineTextInput, "Notes"),
            (Role::DisclosureTriangle, "Details"),
            (Role::Button, "Save"),
        ] {
            let item = host.get_by_role_and_label(role, label);
            let bounds = item.rect();
            assert!(bounds.right() <= 320.0, "{label} fits at {mode:?}");
            assert!(
                bounds.height() >= 48.0 && bounds.width() >= 48.0,
                "{label} {bounds:?} at {mode:?}"
            );
        }
        host.key_press(Key::Tab);
        host.run();
        assert!(
            host.get_by_label("Include notes").is_focused(),
            "{mode:?} first check"
        );
        host.key_press(Key::Space);
        host.run();
        assert_eq!(
            host.get_by_label("Include notes")
                .accesskit_node()
                .toggled(),
            Some(Toggled::True),
            "{mode:?} state"
        );
        assert!(
            !host.get_by_label("Save").accesskit_node().is_disabled(),
            "{mode:?} enabled"
        );
        host.get_by_label("All pages").click();
        host.run();
        assert_eq!(host.state().choice, 2, "{mode:?} pointer choice");
        host.get_by_label("Details").click_accesskit();
        host.run();
        assert!(
            host.query_by_label("Revision").is_some(),
            "{mode:?} reveal metadata"
        );
    }
}

#[test]
fn paint_tokens_are_independent_of_initial_egui_lightness() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let mut style = Style::default();
        for start in [Visuals::dark(), Visuals::light()] {
            style.visuals = start;
            let resolved =
                appearance::brand(&mut style, mode, Density::Comfortable, Motion::Standard);
            assert_eq!(resolved, palette, "{mode:?} returned palette");
            let v = &style.visuals;
            let accent = appearance::colour(palette.accent);
            assert_eq!(v.hyperlink_color, accent, "{mode:?} links");
            assert_eq!(
                v.text_cursor.stroke.color, accent,
                "{mode:?} insertion point"
            );
            assert_eq!(v.widgets.open.bg_stroke.color, accent, "{mode:?} menus");
            assert_eq!(
                v.table.selected_row_fill,
                Some(appearance::colour(palette.selection)),
                "{mode:?} rows"
            );
            assert_eq!(
                v.code.text_color,
                Some(appearance::colour(palette.text)),
                "{mode:?} source"
            );
            assert_eq!(
                v.warn_fg_color,
                appearance::colour(palette.warning),
                "{mode:?} warning"
            );
            assert_eq!(
                v.error_fg_color,
                appearance::colour(palette.error),
                "{mode:?} error"
            );
        }
    }
}
