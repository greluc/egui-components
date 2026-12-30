//! A system signal can wake a resting view without affecting a second window.

use egui::{Id, Shape, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette, Preference, Rgb, Theme};
use flieder_egui::{Density, Motion, ViewTheme, appearance, theme_picker};

#[test]
fn duplicate_pack_identity_is_reported_before_any_control_is_shown() {
    let _host = Harness::new_ui(|ui| {
        let mut chosen = "unknown";
        let result = theme_picker::try_show_packs(
            ui,
            Id::unique("packs"),
            &mut chosen,
            &["day", "night", "day"],
            |_| "Same translated name",
        );
        let failure = result.err();
        assert_eq!(
            failure.as_ref().map(|error| error.key),
            Some("day"),
            "conflicting id"
        );
        assert!(
            failure.is_some_and(|error| error.to_string().contains("day")),
            "diagnostic"
        );
        assert_eq!(chosen, "unknown", "no silent change");
    });
}

fn system(mode: Mode) -> ViewTheme {
    let resolved = Preference::System.resolve(Some(mode), Mode::Light);
    ViewTheme::new(
        Palette::new(resolved, Rgb::SKY),
        Density::Comfortable,
        Motion::Reduced,
    )
}

#[test]
fn changed_background_is_painted_after_the_host_wakes_one_idle_view() {
    let window = |ui: &mut egui::Ui, view: &mut ViewTheme| {
        view.scope(ui, Id::unique("editor"), |ui| {
            ui.label("Contents");
        });
    };
    let mut first = Harness::builder().build_ui_state(window, system(Mode::Dark));
    let mut second = Harness::builder().build_ui_state(window, system(Mode::DarkContrast));
    first.run();
    second.run();
    let ctx = first.ctx.clone();
    assert!(!ctx.has_requested_repaint(), "resting");
    first
        .state_mut()
        .update(&ctx, ViewportId::ROOT, system(Mode::LightContrast));
    assert!(ctx.has_requested_repaint(), "request a real frame");
    first.run();
    let point = first.get_by_label("Contents").rect().center();
    let ink = appearance::colour(Palette::brand(Mode::LightContrast).canvas);
    assert!(
        first
            .output()
            .shapes
            .iter()
            .any(|entry| matches!(&entry.shape, Shape::Rect(frame)
        if frame.rect.contains(point) && frame.fill == ink)),
        "repainted canvas"
    );
    assert_eq!(
        second.state().palette.mode,
        Mode::DarkContrast,
        "other context"
    );
    first
        .state_mut()
        .update(&ctx, ViewportId::ROOT, system(Mode::LightContrast));
    assert!(!ctx.has_requested_repaint(), "no repaint loop");
}

#[test]
fn changing_a_personal_seed_leaves_every_other_role_untouched() {
    for mode in Mode::ALL {
        let default = Palette::new(mode, Rgb::VIOLET);
        let mut personal = Theme::Custom(Rgb::new(0, 132, 120))
            .profile(Density::Comfortable)
            .palette(mode);
        assert_ne!(personal.accent_fill, default.accent_fill, "new seed");
        personal.accent_fill = default.accent_fill;
        personal.accent = default.accent;
        personal.on_accent = default.on_accent;
        personal.selection = default.selection;
        assert_eq!(personal, default, "all other roles");
    }
}
