//! Read a complete theme before creating the first panel.
#![cfg(feature = "theme-file")]

use egui::Style;
use flieder_egui::design::{Mode, Rgb, ThemeFile, ThemeFileError};
use flieder_egui::{Density, Motion, ViewTheme, appearance};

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
