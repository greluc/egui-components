//! Localised profile fields, keyboard cancellation and host-owned palette choice.

use egui::accesskit::Role;
use egui::os::OperatingSystem;
use egui::{Id, Key, Modifiers, Shape, Ui, UiBuilder};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Rgb, Theme, metrics};
use flieder_egui::inputs::{Choice, Choices};
use flieder_egui::system::Settings;
use flieder_egui::{Density, Motion, ViewTheme, typography};

const PERSONAL: Theme = Theme::Custom(Rgb::new(0, 132, 120));
const THEME_HINT: &str = "Einige Farben haben zu wenig Kontrast.";
const MODE_HINT: &str = "Wähle einen Modus mit hohem Kontrast.";
const SCALE: f32 = 3.0;
const THEMES: [Choice<'static, Theme>; 2] = [
    Choice::new(PERSONAL, "Eigene Farben"),
    Choice::new(Theme::Violet, "Violett"),
];
const MODES: [Choice<'static, Mode>; 4] = [
    Choice::new(Mode::Dark, "Dunkel"),
    Choice::new(Mode::Light, "Hell"),
    Choice::new(Mode::DarkContrast, "Dunkel mit hohem Kontrast"),
    Choice::new(Mode::LightContrast, "Hell mit hohem Kontrast"),
];

struct Host {
    theme: Theme,
    mode: Mode,
    confirmed: Option<Theme>,
    received: bool,
    enabled: bool,
}

fn window(os: OperatingSystem) -> Result<Harness<'static, Host>, &'static str> {
    let settings = Settings::default()
        .with_text_scale(SCALE)
        .ok_or("text scale")?;
    let host = Host {
        theme: PERSONAL,
        mode: Mode::Dark,
        confirmed: None,
        received: false,
        enabled: true,
    };
    let builder = Harness::builder()
        .with_size(egui::vec2(480.0, 960.0))
        .with_pixels_per_point(2.0)
        .with_os(os);
    #[cfg(feature = "noto-sans")]
    let builder = builder.with_context_setup(|ctx| {
        use egui::FontDefinitions;

        let mut fonts = FontDefinitions::default();
        typography::install(&mut fonts);
        ctx.set_fonts(fonts);
    });
    Ok(builder.build_ui_state(
        move |ui, host: &mut Host| {
            if host.received && os == OperatingSystem::Mac {
                return;
            }
            let palette = host.theme.profile(Density::Touch).palette(host.mode);
            let view = ViewTheme::new(palette, Density::Touch, Motion::Reduced);
            typography::apply(ui.style_mut());
            ui.set_style(settings.style(ui.style(), view));
            ui.scope_builder(UiBuilder::new().accessibility_role(Role::Dialog), |ui| {
                ui.add_enabled_ui(host.enabled, |ui| fields(ui, host));
                host.received |=
                    ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Period));
            });
        },
        host,
    ))
}

fn fields(ui: &mut Ui, host: &mut Host) {
    let warning = !host.mode.is_contrast();
    let theme = Choices::new(Id::unique("theme"), "Theme", &THEMES)
        .with_hint(warning.then_some(THEME_HINT));
    if let Some(next) = theme.combo(ui, host.theme) {
        host.confirmed = Some(next);
        if next != host.theme {
            host.theme = next;
            host.mode = Mode::Dark;
        }
    }
    let mode = Choices::new(Id::unique("mode"), "Profilmodus", &MODES)
        .with_hint(warning.then_some(MODE_HINT));
    if let Some(next) = mode.combo(ui, host.mode) {
        host.mode = next;
    }
}

fn open(host: &mut Harness<'_, Host>, label: &str) {
    host.get_by_role_and_label(Role::ComboBox, label).focus();
    host.run();
    host.key_press(Key::Space);
    host.run();
    host.get_by_role_and_label(Role::ListBox, label);
}

#[test]
fn command_period_cancels_the_list_before_the_dialog() -> Result<(), &'static str> {
    for (field, preview) in [("Theme", "Violett"), ("Profilmodus", "Hell")] {
        for (navigate, chord) in [
            (false, Modifiers::COMMAND),
            (true, Modifiers::COMMAND | Modifiers::MAC_CMD),
        ] {
            let mut host = window(OperatingSystem::Mac)?;
            open(&mut host, field);
            if navigate {
                host.key_press(Key::ArrowDown);
                host.run();
                assert!(
                    host.get_by_role_and_label(Role::ListBoxOption, preview)
                        .is_focused(),
                    "arrow previews {preview}"
                );
            }
            host.key_press_modifiers(chord, Key::Period);
            host.run();
            assert!(!host.state().received, "only the {field} list cancels");
            assert!(host.query_by_role(Role::ListBox).is_none(), "list closed");
            let opener = host.get_by_role_and_label(Role::ComboBox, field);
            assert!(opener.is_focused(), "back to {field}");
            assert_eq!(
                opener.accesskit_node().data().is_expanded(),
                Some(false),
                "collapsed"
            );
            assert_eq!(host.state().confirmed, None, "no confirmation");
            assert_eq!(host.state().theme, PERSONAL, "theme unchanged");
            assert_eq!(host.state().mode, Mode::Dark, "palette unchanged");
            host.key_press_modifiers(chord, Key::Period);
            host.run();
            assert!(host.state().received, "dialog handles the second press");
            assert!(host.query_by_role(Role::Dialog).is_none(), "dialog closed");
        }
    }
    Ok(())
}

#[test]
fn windows_and_linux_keep_control_period_available() -> Result<(), &'static str> {
    for os in [OperatingSystem::Windows, OperatingSystem::Nix] {
        let mut host = window(os)?;
        open(&mut host, "Theme");
        host.key_press_modifiers(Modifiers::CTRL | Modifiers::COMMAND, Key::Period);
        host.run();
        assert!(host.state().received, "{os:?} host receives the shortcut");
        assert!(
            host.get_by_role_and_label(Role::ListBoxOption, "Eigene Farben")
                .is_focused(),
            "{os:?} list stays active"
        );
    }
    Ok(())
}

fn check_hints(host: &Harness<'_, Host>, visible: bool) {
    for (field, hint) in [("Theme", THEME_HINT), ("Profilmodus", MODE_HINT)] {
        let opener = host.get_by_role_and_label(Role::ComboBox, field);
        assert_eq!(
            opener.accesskit_node().data().description(),
            visible.then_some(hint),
            "{field} description"
        );
        assert_eq!(
            host.query_by_value(hint).is_some(),
            visible,
            "{field} visible label"
        );
        let painted =
            host.output().shapes.iter().find(
                |clip| matches!(&clip.shape, Shape::Text(text) if text.galley.text() == hint),
            );
        assert_eq!(painted.is_some(), visible, "{field} hint paint");
        if let Some(clip) = painted
            && let Shape::Text(text) = &clip.shape
        {
            let expected = SCALE * f32::from(metrics::SUPPORT);
            assert!(
                text.galley.job.sections.iter().all(|section| {
                    (section.format.font_id.size - expected).abs() < f32::EPSILON
                }),
                "300% hint text"
            );
            assert!(
                text.galley.rows.len() > 1 && !text.galley.elided,
                "wrapped {field} hint"
            );
            assert!(
                clip.clip_rect.contains_rect(text.visual_bounding_rect()),
                "unclipped {field} hint"
            );
        }
    }
}

#[test]
fn disabled_fields_keep_their_hints_without_opening() -> Result<(), &'static str> {
    let mut host = window(OperatingSystem::Windows)?;
    host.state_mut().enabled = false;
    host.run();
    check_hints(&host, true);
    for label in ["Theme", "Profilmodus"] {
        let field = host.get_by_role_and_label(Role::ComboBox, label);
        assert!(field.accesskit_node().is_disabled(), "disabled {label}");
        field.click();
        host.run();
        assert!(
            host.query_by_role(Role::ListBox).is_none(),
            "{label} stays closed"
        );
    }
    Ok(())
}

#[test]
fn hints_follow_the_palette_and_reconfirming_the_profile_keeps_it() -> Result<(), &'static str> {
    let mut host = window(OperatingSystem::Nix)?;
    for mode in Mode::ALL {
        host.state_mut().mode = mode;
        host.run();
        check_hints(&host, !mode.is_contrast());
    }
    host.state_mut().mode = Mode::Dark;
    host.run();
    check_hints(&host, true);
    open(&mut host, "Profilmodus");
    host.key_press(Key::End);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().mode, Mode::LightContrast, "chosen palette");
    check_hints(&host, false);
    open(&mut host, "Theme");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(
        host.state().confirmed,
        Some(PERSONAL),
        "same key is still a confirmation"
    );
    assert_eq!(
        host.state().mode,
        Mode::LightContrast,
        "unchanged profile keeps palette"
    );
    check_hints(&host, false);
    Ok(())
}
