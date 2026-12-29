//! Read a complete theme before creating the first panel.
#![cfg(feature = "theme-file")]

use egui::{Id, Style, Ui, ViewportId};
use egui_kittest::Harness;
use flieder_egui::design::{
    Mode, Rgb, ThemeDocument, ThemeDocumentError, ThemeFile, ThemeFileError,
};
use flieder_egui::{Density, Motion, ViewTheme, appearance};

#[test]
fn same_id_edits_change_only_the_target_view_in_each_mode() -> Result<(), ThemeDocumentError> {
    let source = br##"schema = 2
id = "coast"
name = "Coast"
accent = "#E77E23"
[dark]
link = "#B9BCC1"
"##;
    let original = ThemeDocument::parse(source)?;
    let mut revision = ThemeDocument::parse(source)?;
    revision.set_accent(Rgb::TEAL)?;
    assert_eq!(
        original.theme().id(),
        revision.theme().id(),
        "stable profile"
    );
    for mode in Mode::ALL {
        let start = ViewTheme::from_file(original.theme(), mode, Density::Compact, Motion::Reduced);
        let sibling =
            ViewTheme::from_file(original.theme(), mode, Density::Touch, Motion::Standard);
        let next = ViewTheme::from_file(revision.theme(), mode, start.density, start.motion);
        let mut host = Harness::new_ui_state(
            |ui, edited: &mut ViewTheme| {
                let outer = ui.visuals().widgets.active.bg_stroke;
                let expected = if *edited == start {
                    original.theme()
                } else {
                    revision.theme()
                };
                check_scope(ui, "edited", edited, expected, mode);
                check_scope(ui, "sibling", &sibling, original.theme(), mode);
                assert_eq!(
                    ui.visuals().widgets.active.bg_stroke,
                    outer,
                    "{mode:?} parent"
                );
            },
            start,
        );
        let context = host.ctx.clone();
        host.state_mut().update(&context, ViewportId::ROOT, next);
        host.run();
        assert_ne!(
            host.state().palette.accent,
            start.palette.accent,
            "{mode:?} reload"
        );
    }
    Ok(())
}

fn check_scope(ui: &mut Ui, key: &str, view: &ViewTheme, file: &ThemeFile, mode: Mode) {
    view.scope(ui, Id::unique(key), |ui| {
        assert_eq!(
            ui.visuals().widgets.active.bg_stroke.color,
            appearance::colour(file.palette(mode).accent),
            "{key} accent in {mode:?}"
        );
        assert_eq!(
            ui.visuals().hyperlink_color,
            appearance::colour(file.controls(mode).link),
            "{key} link in {mode:?}"
        );
    });
}

#[test]
fn same_id_reload_updates_controls_and_keeps_motion_and_density() -> Result<(), ThemeFileError> {
    let source = r##"schema = 1
id = "coast"
name = "Coast"
accent = "#008478"
[dark]
link = "#B9BCC1"
"##;
    let mut style = Style::default();
    for (hex, link) in [
        ("#B9BCC1", Rgb::new(0xb9, 0xbc, 0xc1)),
        ("#FFFFFF", Rgb::WHITE),
    ] {
        let file = ThemeFile::parse(&source.replace("#B9BCC1", hex))?;
        let view = ViewTheme::from_file(&file, Mode::Dark, Density::Compact, Motion::Reduced);
        view.apply(&mut style);
        assert_eq!(
            style.visuals.hyperlink_color,
            appearance::colour(link),
            "changed link"
        );
        assert!(
            (style.spacing.interact_size.y - 28.0).abs() < f32::EPSILON,
            "compact target"
        );
        assert_eq!(view.motion, Motion::Reduced, "motion");
    }
    Ok(())
}
