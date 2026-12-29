//! Independent updates for desktop appearance and accessibility.

use egui::{Id, Shape, Style, TextStyle, ViewportId};
use egui_kittest::Harness;
use flieder_egui::design::{Mode, Palette, Preference, SystemMode};
use flieder_egui::system::{DisplayScale, Settings};
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance};

#[test]
fn no_preference_and_an_absent_report_have_distinct_fallbacks() {
    for (report, expected) in [
        (SystemMode::Unreported, Mode::Light),
        (SystemMode::NoPreference, Mode::Dark),
        (
            SystemMode::Preferred(Mode::LightContrast),
            Mode::LightContrast,
        ),
    ] {
        assert_eq!(
            Preference::System.resolve_report(report, Mode::Light, Mode::Dark),
            expected,
            "host-defined default"
        );
        assert_eq!(
            Preference::Fixed(Mode::DarkContrast).resolve_report(report, Mode::Light, Mode::Dark),
            Mode::DarkContrast,
            "fixed"
        );
    }
}

#[test]
fn a_fixed_palette_still_follows_text_cursor_and_motion_in_an_idle_window() {
    let view = ViewTheme::new(
        Palette::brand(Mode::Light),
        Density::Comfortable,
        Motion::Standard,
    );
    let mut baseline = Style::default();
    let original = baseline.visuals.text_cursor.stroke.width;
    baseline
        .text_styles
        .insert(TextStyle::Button, egui::FontId::proportional(14.0));
    let mut host = Harness::builder().build_ui_state(
        |ui, settings: &mut Settings| {
            ui.set_style(settings.style(&baseline, view));
            ui.add(Action::new(Id::unique("save"), "Save"));
        },
        Settings::default(),
    );
    host.run();
    let ctx = host.ctx.clone();
    let next = Settings::default()
        .with_text_scale(2.0)
        .map(|s| s.with_cursor_width(5).with_motion(Motion::Reduced));
    assert!(next.is_some(), "finite scale");
    host.state_mut().update(&ctx, ViewportId::ROOT, next);
    assert!(
        ctx.has_requested_repaint(),
        "fixed mode wakes for accessibility changes"
    );
    host.run();
    let style = host.state().style(&baseline, view);
    assert!(
        (style.visuals.text_cursor.stroke.width - 5.0).abs() < f32::EPSILON,
        "caret"
    );
    assert!(style.animation_time.abs() < f32::EPSILON, "reduced");
    assert_eq!(
        style.visuals.panel_fill,
        appearance::colour(view.palette.canvas),
        "fixed mode"
    );
    assert!(host.output().shapes.iter().any(|entry| matches!(&entry.shape,Shape::Text(text)
        if text.galley.text()=="Save" && text.galley.job.sections.iter().any(|section| (section.format.font_id.size-28.0).abs()<f32::EPSILON))),"scaled once");
    host.state_mut().update(&ctx, ViewportId::ROOT, None);
    assert!(
        !ctx.has_requested_repaint(),
        "missing report retains the snapshot"
    );
    host.state_mut()
        .update(&ctx, ViewportId::ROOT, Some(Settings::default()));
    host.run();
    let reset = host.state().style(&baseline, view);
    assert!(
        (reset.visuals.text_cursor.stroke.width - original).abs() < f32::EPSILON,
        "restore original caret"
    );
}

#[test]
fn x11_keeps_its_initial_embedded_factor_after_a_late_report() {
    let mut display = DisplayScale::x11();
    assert!((display.zoom(1.25) - 1.25).abs() < f32::EPSILON, "waiting");
    display.observe(None);
    display.observe(Settings::default().with_text_scale(1.25));
    assert!(
        (display.zoom(1.25) - 1.0).abs() < f32::EPSILON,
        "one correction"
    );
    display.observe(Settings::default().with_text_scale(2.0));
    assert!(
        (display.zoom(1.25) - 1.0).abs() < f32::EPSILON,
        "fixed display fraction"
    );
    let mut direct = DisplayScale::default();
    direct.observe(Settings::default().with_text_scale(2.0));
    assert!(
        (direct.zoom(1.25) - 1.25).abs() < f32::EPSILON,
        "ordinary scale"
    );
    for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(
            Settings::default().with_text_scale(invalid).is_none(),
            "unsupported scale"
        );
    }
}
