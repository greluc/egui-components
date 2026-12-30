//! Public controls used together in the native reference host.

use std::error::Error;

use egui::accesskit::{Invalid, Role, Toggled};
use egui::{Key, Modifiers, Ui, Vec2, Window};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb, Theme};
use flieder_egui::i18n::Catalogue;
use flieder_egui::{Density, Motion, ViewTheme, appearance};

use crate::controls::Controls;
use crate::studio;
use crate::theme_settings::ThemeSettings;
use crate::workspace::{View, Workspace};

#[test]
fn theme_settings_also_reflow_the_live_controls_independently_of_colour()
-> Result<(), flieder_egui::i18n::Error> {
    let labels = Catalogue::try_new("en-GB", [])?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(720.0, 900.0))
        .build_ui_state(
            |ui, settings: &mut ThemeSettings| {
                settings.resolve(Mode::Dark).apply(ui.style_mut());
                settings.show(ui, &labels);
            },
            ThemeSettings::default(),
        );
    let original = host.state_mut().resolve(Mode::Dark);
    assert_eq!(original.density, Density::Comfortable, "desktop start");
    host.get_by_role_and_label(Role::RadioButton, "Compact")
        .click();
    host.run();
    let compact = host.state_mut().resolve(Mode::Dark);
    assert_eq!(
        compact.density,
        Density::Compact,
        "use the saved preference"
    );
    assert_eq!(compact.palette, original.palette, "retain the same colours");
    assert_eq!(compact.motion, original.motion, "retain reduced motion");
    host.get_by_label("Reset").click();
    host.run();
    assert_eq!(
        host.state_mut().resolve(Mode::Light).density,
        Density::Compact,
        "independent of theme reset and mode"
    );
    Ok(())
}

#[test]
fn theme_settings_keep_custom_seeds_across_preset_and_preview_changes()
-> Result<(), flieder_egui::i18n::Error> {
    let labels = Catalogue::try_new("en-GB", [])?;
    let mode = Mode::Light;
    let mut host = Harness::builder()
        .with_size(egui::vec2(320.0, 680.0))
        .with_pixels_per_point(1.5)
        .with_context_setup(appearance::install)
        .build_ui_state(
            |ui, settings: &mut ThemeSettings| {
                settings.resolve(mode).apply(ui.style_mut());
                settings.show(ui, &labels);
            },
            ThemeSettings::default(),
        );
    host.get_by_label("Teal").click();
    host.run();
    let original = host.state_mut().resolve(mode).palette;
    assert_eq!(original.accent_fill, Rgb::TEAL, "preset changes the report");
    host.get_by_role_and_label(Role::TextInput, "Accent colour")
        .focus();
    host.run();
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    host.get_by_label("Accent colour").type_text("#007161");
    host.run();
    let custom = Rgb::new(0x00, 0x71, 0x61);
    assert_eq!(
        host.state_mut().resolve(mode).palette.accent_fill,
        custom,
        "live preview"
    );
    host.get_by_label("Apply").click();
    host.run();
    host.get_by_label("Preview report").click();
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Button, "Close")
            .is_focused(),
        "keyboard enters themed preview"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_label("Preview report").is_focused(),
        "focus returns to opener"
    );
    host.get_by_label("Reset").click();
    host.run();
    assert_eq!(
        host.state_mut().resolve(mode).palette.accent_fill,
        Palette::brand(mode).accent_fill,
        "reset"
    );
    host.get_by_label("Custom").click();
    host.run();
    assert_eq!(
        host.state_mut().resolve(mode).palette.accent_fill,
        custom,
        "saved accent"
    );
    Ok(())
}

#[test]
fn live_updates_reach_child_windows_without_a_mode_change() {
    for mode in Mode::ALL {
        let initial = ViewTheme::new(Palette::brand(mode), Density::Touch, Motion::Reduced);
        let mut applied = None;
        let mut host = Harness::builder().build_ui_state(
            |ui, selected: &mut ViewTheme| {
                studio::sync(ui.ctx(), &mut applied, *selected);
                Window::new("Details").show(ui.ctx(), |ui| {
                    let visuals = ui.visuals();
                    assert_eq!(
                        visuals.hyperlink_color,
                        appearance::colour(selected.palette.accent),
                        "link in {mode:?}"
                    );
                    assert_eq!(
                        visuals.table.stripe_fill,
                        Some(appearance::colour(selected.palette.panel)),
                        "table stripes in {mode:?}"
                    );
                    assert_eq!(
                        visuals.image_loading_spinners,
                        selected.motion == Motion::Standard,
                        "loading motion in {mode:?}"
                    );
                    assert_eq!(
                        ui.spacing().interact_size.y,
                        selected.density.target(),
                        "target size in {mode:?}"
                    );
                });
            },
            initial,
        );
        host.state_mut().palette = Palette::new(mode, Rgb::TEAL);
        host.run();
        host.state_mut().palette.panel = initial.palette.control;
        host.run();
        host.state_mut().density = Density::Comfortable;
        host.run();
        host.state_mut().motion = Motion::Standard;
        host.run();
        *host.state_mut() = initial;
        host.run();
    }
}

#[test]
fn docked_and_tiled_data_are_available_without_dragging() {
    for view in [View::Dock, View::Tiles] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(320.0, 620.0))
            .build_ui_state(
                |ui, work: &mut Workspace| {
                    let _palette = appearance::brand(
                        ui.style_mut(),
                        Mode::DarkContrast,
                        Density::Touch,
                        Motion::Reduced,
                    );
                    let result = work.show(ui, view);
                    assert!(
                        result.is_ok(),
                        "{view:?} failed to show the report: {result:?}"
                    );
                },
                Workspace::new(),
            );
        host.key_press(Key::Tab);
        host.run();
        let trend = if view == View::Dock {
            assert!(
                host.get_by_role_and_label(Role::Tab, "Trend").is_focused(),
                "single dock stop"
            );
            host.key_press(Key::ArrowRight);
            (Role::Tab, "Trend")
        } else {
            host.key_press(Key::Tab);
            host.run();
            let button = host.get_by_role_and_label(Role::Button, "Show values");
            assert!(button.is_focused(), "{view:?} keyboard action");
            host.key_press(Key::Enter);
            (Role::Button, "Show trend")
        };
        host.run();
        assert!(
            host.query_by_label("Completed reviews").is_some(),
            "{view:?} values"
        );
        host.get_by_role_and_label(trend.0, trend.1).click();
        host.run();
        assert!(host.query_by_role(Role::Image).is_some(), "{view:?} trend");
    }
}

#[test]
fn docked_report_switches_in_a_short_enlarged_view() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            |ui, work: &mut Workspace| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::LightContrast,
                    Density::Touch,
                    Motion::Reduced,
                );
                ui.style_mut().override_font_id = Some(egui::FontId::proportional(28.0));
                let result = work.show(ui, View::Dock);
                assert!(result.is_ok(), "report dock {result:?}");
            },
            Workspace::new(),
        );
    let trend = host.get_by_role_and_label(Role::Tab, "Trend");
    let values = host.get_by_role_and_label(Role::Tab, "Values");
    assert!(
        values.rect().height() >= 48.0 && values.rect().left() - trend.rect().right() >= 12.0,
        "touch targets"
    );
    values.click();
    host.run();
    assert!(
        host.query_by_label("Completed reviews").is_some(),
        "values tab"
    );
    host.set_size(egui::vec2(172.0, 300.0));
    host.run();
    let chooser = host.get_by_role_and_label(Role::Button, "Report panels");
    assert!(
        chooser.is_focused() && chooser.rect().right() <= 172.0,
        "focused compact chooser"
    );
    chooser.click();
    host.run();
    host.get_by_role_and_label(Role::MenuItemRadio, "Trend")
        .click();
    host.run();
    assert!(
        host.query_by_role(Role::Image).is_some(),
        "chart from overflow"
    );
}

#[test]
fn keyboard_and_pointer_switch_views_in_a_narrow_window() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(320.0, 480.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            |ui, view: &mut View| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::DarkContrast,
                    Density::Touch,
                    Motion::Reduced,
                );
                view.choose(ui);
            },
            View::Overview,
        );
    for _ in 0..2 {
        host.key_press(Key::Tab);
        host.run();
    }
    assert!(host.get_by_label("All weeks").is_focused(), "tab order");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(*host.state(), View::Archive, "keyboard navigation");
    let controls = host.get_by_role_and_label(Role::Button, "Controls");
    assert!(controls.rect().right() <= 320.0, "wrapped view chooser");
    controls.click();
    host.run();
    assert_eq!(*host.state(), View::Controls, "pointer navigation");
    let selected = host.get_by_label("Controls");
    assert_eq!(
        selected.accesskit_node().toggled(),
        Some(Toggled::True),
        "selection"
    );
}

fn byline(
    mode: Mode,
    size: Vec2,
    scale: f32,
) -> Result<Harness<'static, Controls>, Box<dyn Error + Send + Sync>> {
    let palette = Palette::brand(mode);
    Ok(Harness::builder()
        .with_size(size)
        .with_pixels_per_point(scale)
        .with_context_setup(appearance::install)
        .build_ui_state(
            move |ui: &mut Ui, form: &mut Controls| {
                appearance::complete(ui.style_mut(), &palette, Density::Touch, Motion::Reduced);
                form.show(ui, &palette);
            },
            Controls::try_new()?,
        ))
}

#[test]
fn committed_text_size_changes_the_marker() -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut host = byline(Mode::DarkContrast, egui::vec2(320.0, 1024.0), 2.0)?;
    let before = host.get_by_label("Sample name").rect().width();
    host.get_by_role_and_label(Role::Slider, "Text size")
        .focus();
    host.run();
    host.key_press(Key::End);
    host.run();
    assert!(
        host.get_by_label("Sample name").rect().width() > before,
        "the committed text size changes the measured marker"
    );
    host.get_by_label("Deutsch").click();
    host.run();
    host.get_by_label("Zurücksetzen").click();
    host.run();
    let size = host.get_by_role_and_label(Role::Slider, "Schriftgröße");
    assert_eq!(
        size.accesskit_node().data().value(),
        Some("18 pt"),
        "the same reset restores the size"
    );
    Ok(())
}

#[test]
fn marker_placement_is_localised_and_reset_by_the_form() -> Result<(), Box<dyn Error + Send + Sync>>
{
    let mut host = byline(Mode::Dark, egui::vec2(1080.0, 760.0), 1.5)?;
    host.get_by_role_and_label(Role::Slider, "Horizontal position")
        .set_value_accesskit(0.75);
    host.run();
    host.get_by_label("Deutsch").click();
    host.run();
    let horizontal = host.get_by_role_and_label(Role::Slider, "Horizontale Position");
    assert_eq!(
        horizontal.accesskit_node().data().value(),
        Some("75 %"),
        "language change retains the committed coordinate"
    );
    host.get_by_label("Zurücksetzen").click();
    host.run();
    let restored = host.get_by_role_and_label(Role::Slider, "Horizontale Position");
    assert_eq!(
        restored.accesskit_node().data().value(),
        Some("50 %"),
        "the host chooses the reset position"
    );
    Ok(())
}

#[test]
fn german_controls_keep_the_draft_across_reflow() -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut host = byline(Mode::LightContrast, egui::vec2(320.0, 680.0), 1.0)?;
    host.get_by_label("Deutsch").click();
    host.run();
    let disabled = host.get_by_label("Übernehmen");
    assert!(disabled.accesskit_node().is_disabled(), "no blank byline");
    let field = host.get_by_role_and_label(Role::TextInput, "Dein Name");
    field.click();
    host.run();
    host.get_by_role_and_label(Role::TextInput, "Dein Name")
        .type_text(" ");
    host.run();
    let input = host.get_by_role_and_label(Role::TextInput, "Dein Name");
    assert_eq!(
        input.accesskit_node().data().invalid(),
        Some(Invalid::True),
        "whitespace"
    );
    input.type_text("Ada");
    host.run();
    host.set_size(egui::vec2(1240.0, 600.0));
    host.run();
    host.get_by_label("Übernehmen").click();
    host.run();
    let message = host.get_by_role_and_label(Role::Status, "Name übernommen.");
    assert!(
        message.rect().left() > host.get_by_label("Übernehmen").rect().right(),
        "status in second pane"
    );
    assert!(host.query_by_label("Ada").is_some(), "trimmed preview");
    Ok(())
}

#[test]
fn changing_between_custom_violet_and_brand_repaints_without_switching_modes() {
    let mut settings = ThemeSettings::default();
    for mode in Mode::ALL {
        settings.select(Theme::Custom(Rgb::VIOLET));
        assert_eq!(
            settings.resolve(mode).palette,
            Palette::new(mode, Rgb::VIOLET),
            "personal"
        );
        settings.select(Theme::Violet);
        assert_eq!(
            settings.resolve(mode).palette,
            Palette::brand(mode),
            "brand"
        );
        assert_eq!(
            settings.header(),
            (Rgb::AUBERGINE, Rgb::WHITE),
            "brand title"
        );
    }
}
