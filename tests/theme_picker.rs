//! Theme selection, stable identity and translated layout through the public widget API.

use egui::accesskit::{Role, Toggled};
use egui::{Id, Key, Rect};
use egui_components::design::{Message, Mode, Palette, Rgb, Theme};
use egui_components::{appearance, theme_picker};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

const CUSTOM: Rgb = Rgb::new(102, 12, 144);

struct Settings {
    theme: Theme,
    language: &'static str,
    custom: Option<Rgb>,
}

fn settings_picker(mode: Mode, settings: Settings) -> Harness<'static, Settings> {
    Harness::builder().build_ui_state(
        move |ui, state: &mut Settings| {
            appearance::apply(ui.style_mut(), &Palette::new(mode, state.theme.accent()));
            theme_picker::show(
                ui,
                Id::unique("profile"),
                &mut state.theme,
                state.custom,
                |message| message.resolve(state.language, None),
            );
        },
        settings,
    )
}

#[test]
fn keyboard_focus_and_selection_survive_a_language_change_in_every_mode() {
    for mode in Mode::ALL {
        let mut picker = settings_picker(
            mode,
            Settings {
                theme: Theme::Violet,
                language: "en-GB",
                custom: None,
            },
        );
        assert!(
            picker.query_by_label("Custom").is_none(),
            "{mode:?} has no custom seed"
        );
        picker.get_by_label("Sky blue").focus();
        picker.run();
        picker.key_press(Key::Enter);
        picker.run();
        assert_eq!(picker.state().theme, Theme::Sky, "{mode:?} keyboard choice");
        picker.state_mut().language = "de-DE";
        picker.run();
        let sky = picker.get_by_label("Himmelblau");
        assert!(sky.is_focused(), "{mode:?} retains the focused theme");
        assert_eq!(sky.accesskit_node().role(), Role::Button, "{mode:?} role");
        assert_eq!(
            sky.accesskit_node().toggled(),
            Some(Toggled::True),
            "{mode:?} selected"
        );
        let violet = picker.get_by_label("Dunkelviolett");
        assert_eq!(
            violet.accesskit_node().toggled(),
            Some(Toggled::False),
            "{mode:?} deselected"
        );
    }
}

#[test]
fn an_active_custom_colour_survives_withdrawing_the_host_suggestion() {
    let mut picker = settings_picker(
        Mode::Light,
        Settings {
            theme: Theme::Sky,
            language: "de-DE",
            custom: Some(CUSTOM),
        },
    );
    let custom = Message::Custom.resolve("de-DE", None);
    picker.get_by_label(custom).click_accesskit();
    picker.run();
    assert_eq!(picker.state().theme, Theme::Custom(CUSTOM), "use host seed");
    picker.state_mut().custom = Some(Rgb::TEAL);
    picker.run();
    picker.get_by_label(custom).click_accesskit();
    picker.run();
    assert_eq!(
        picker.state().theme,
        Theme::Custom(CUSTOM),
        "prefer the personal colour"
    );
    picker.state_mut().custom = None;
    picker.run();
    assert_eq!(
        picker.get_by_label(custom).accesskit_node().toggled(),
        Some(Toggled::True),
        "show the active custom theme",
    );
    picker.get_by_label("Orange").click();
    picker.run();
    assert_eq!(
        picker.state().theme,
        Theme::Orange,
        "switch back by pointer"
    );
    assert!(
        picker.query_by_label(custom).is_none(),
        "remove the unused custom choice"
    );
}

#[test]
fn disabled_translated_choices_wrap_inside_a_narrow_panel() {
    let long = "Benutzerdefinierte Akzentfarbe für diese persönliche Arbeitsumgebung";
    for scale in [1.5, 2.0] {
        let mut available = Rect::NOTHING;
        let mut theme = Theme::Orange;
        let picker = Harness::builder()
            .with_pixels_per_point(scale)
            .with_size(egui::vec2(180.0, 480.0))
            .build_ui(|ui| {
                ui.add_enabled_ui(false, |ui| {
                    available = ui.available_rect_before_wrap();
                    theme_picker::show(
                        ui,
                        Id::unique("profile"),
                        &mut theme,
                        Some(CUSTOM),
                        |key| key.resolve("de-DE", (key == Message::Custom).then_some(long)),
                    );
                });
            });
        let custom = picker.get_by_label(long);
        assert!(custom.accesskit_node().is_disabled(), "disabled at {scale}");
        let bounds = custom.rect();
        assert!(
            bounds.height() > picker.get_by_label("Orange").rect().height(),
            "wrap at {scale}"
        );
        drop(picker);
        assert!(
            available.expand(1.0).contains_rect(bounds),
            "fit at {scale}: {bounds:?}"
        );
    }
}
