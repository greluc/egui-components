//! Personal accent preview and localised editing through the public widget API.

use egui::accesskit::{Invalid, Role};
use egui::{Id, Key, Modifiers, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::appearance;
use flieder_egui::design::{Message, Mode, Palette, Rgb, Theme};
use flieder_egui::theme_editor::{self, Draft, Edit};

const ERROR: &str = "Enter a colour in the form #RRGGBB.";
const CUSTOM: Theme = Theme::Custom(Rgb::new(0xab, 0x03, 0xfe));

struct Host {
    draft: Draft,
    last: Option<Edit>,
}

fn editor(ui: &mut Ui, host: &mut Host) {
    let palette = Palette::new(Mode::Dark, host.draft.preview().accent());
    appearance::apply(ui.style_mut(), &palette);
    if let Some(edit) = theme_editor::show(
        ui,
        Id::unique("accent"),
        &mut host.draft,
        Theme::Teal,
        ERROR,
        |message| message.resolve("en-GB", None),
    ) {
        host.last = Some(edit);
    }
}

fn settings() -> Harness<'static, Host> {
    Harness::builder()
        .with_context_setup(appearance::install)
        .build_ui_state(
            editor,
            Host {
                draft: Draft::new(Theme::Orange),
                last: None,
            },
        )
}

fn replace(host: &mut Harness<'_, Host>, text: &str) {
    host.get_by_role_and_label(Role::TextInput, "Accent colour")
        .focus();
    host.run();
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    host.get_by_label("Accent colour").type_text(text);
    host.run();
}

#[test]
fn applying_the_preview_commits_the_exact_seed_once() {
    let mut host = settings();
    replace(&mut host, "#Ab03fE");
    assert_eq!(
        host.state().draft.preview(),
        CUSTOM,
        "preview uses all three channels"
    );
    assert_eq!(
        host.state().draft.saved(),
        Theme::Orange,
        "typing only previews"
    );
    assert_eq!(host.state().last, None, "typing emits no command");
    host.get_by_label("Apply").focus();
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().last,
        Some(Edit::Apply),
        "keyboard confirmation"
    );
    assert_eq!(host.state().draft.saved(), CUSTOM, "preserve original seed");
    host.state_mut().last = None;
    host.run();
    assert_eq!(host.state().last, None, "no repeated confirmation");
}

#[test]
fn malformed_input_is_explained_and_cancel_restores_the_original_preset() {
    let mut host = settings();
    for bad in [
        "#ABC",
        "AABBCC",
        "#BEEF00FF",
        "#+00FFF",
        "#00ABCG",
        "#ÄA9FF",
    ] {
        replace(&mut host, bad);
        let field = host.get_by_role_and_label(Role::TextInput, "Accent colour");
        assert_eq!(
            field.accesskit_node().data().invalid(),
            Some(Invalid::True),
            "{bad}"
        );
        assert_eq!(
            field.accesskit_node().description().as_deref(),
            Some(ERROR),
            "{bad}"
        );
        assert!(field.is_focused(), "{bad} stays editable");
        let apply = host.get_by_label("Apply");
        assert!(
            apply.accesskit_node().is_disabled(),
            "{bad} cannot be applied"
        );
        apply.click();
        host.run();
        assert_eq!(host.state().last, None, "{bad} leaves the choice intact");
        assert_eq!(
            host.state().draft.preview(),
            Theme::Orange,
            "{bad} fallback"
        );
    }
    replace(&mut host, "#ab03fe");
    assert_eq!(
        host.state().draft.preview(),
        CUSTOM,
        "preview the correction"
    );
    host.get_by_label("Cancel").click();
    host.run();
    assert_eq!(
        host.state().last,
        Some(Edit::Cancel),
        "pointer cancellation"
    );
    assert_eq!(
        host.state().draft.preview(),
        Theme::Orange,
        "restore named choice"
    );
    let field = host.get_by_role_and_label(Role::TextInput, "Accent colour");
    assert_eq!(
        field.accesskit_node().value().as_deref(),
        Some("#E77E23"),
        "restore text"
    );
    assert_eq!(
        field.accesskit_node().data().invalid(),
        None,
        "clear correction"
    );
}

#[test]
fn resetting_an_applied_choice_uses_the_host_default() {
    let mut host = settings();
    replace(&mut host, "#AB03FE");
    host.get_by_label("Apply").click_accesskit();
    host.run();
    replace(&mut host, "#000000");
    host.get_by_label("Cancel").click_accesskit();
    host.run();
    assert_eq!(
        host.state().draft.preview(),
        CUSTOM,
        "cancel to latest saved seed"
    );
    host.get_by_label("Reset").click_accesskit();
    host.run();
    assert_eq!(host.state().last, Some(Edit::Reset), "explicit reset");
    assert_eq!(
        host.state().draft.saved(),
        Theme::Teal,
        "reset to host default"
    );
    assert_eq!(
        host.state().draft.preview(),
        Theme::Teal,
        "preview new default"
    );
}

#[test]
fn narrow_disabled_editor_wraps_translated_commands_at_large_scales() {
    let accent = "Benutzerdefinierte Akzentfarbe in hexadezimaler Form";
    let reset = "Die ursprüngliche Farbgebung des Programms wiederherstellen";
    let label = |key: Message| {
        let overrides = [(Message::Accent, accent), (Message::Reset, reset)];
        let copy = overrides
            .into_iter()
            .find_map(|(id, text)| (key == id).then_some(text));
        key.resolve("de-DE", copy)
    };
    for mode in Mode::ALL {
        for scale in [1.5, 2.0] {
            let mut host = Harness::builder()
                .with_size(egui::vec2(180.0, 620.0))
                .with_pixels_per_point(scale)
                .with_context_setup(appearance::install)
                .build_ui_state(
                    |ui, draft| {
                        appearance::apply(ui.style_mut(), &Palette::brand(mode));
                        ui.add_enabled_ui(false, |ui| {
                            let edit = theme_editor::show(
                                ui,
                                Id::unique("profile"),
                                draft,
                                Theme::Sky,
                                "Gib eine Farbe im Format #RRGGBB ein.",
                                label,
                            );
                            assert_eq!(edit, None, "{mode:?} disabled commands at {scale}");
                        });
                    },
                    Draft::new(CUSTOM),
                );
            let field = host.get_by_role_and_label(Role::TextInput, accent);
            assert!(
                field.accesskit_node().is_disabled(),
                "{mode:?} input at {scale}"
            );
            assert!(
                field.rect().right() <= 180.0,
                "{mode:?} input width at {scale}"
            );
            for name in ["Übernehmen", "Abbrechen", reset] {
                let button = host.get_by_role_and_label(Role::Button, name);
                assert!(
                    button.accesskit_node().is_disabled(),
                    "{mode:?} {name} at {scale}"
                );
                assert!(
                    button.rect().right() <= 180.0,
                    "{mode:?} {name} width at {scale}"
                );
            }
            host.get_by_label(reset).click();
            host.run();
            assert_eq!(
                host.state().preview(),
                CUSTOM,
                "{mode:?} no reset at {scale}"
            );
        }
    }
}
