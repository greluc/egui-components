//! Full style application on previously configured hosts.

use egui::{Color32, Shadow, Style};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::{Density, Motion, appearance};

#[test]
fn brand_switches_resolve_explicit_native_paint_roles() {
    let mut style = Style::default();
    for mode in Mode::ALL {
        let palette = appearance::brand(&mut style, mode, Density::Touch, Motion::Reduced);
        assert_eq!(
            palette,
            Palette::brand(mode),
            "verified profile for {mode:?}"
        );
        let visuals = &style.visuals;
        assert!(
            (visuals.disabled_alpha - 1.0).abs() < f32::EPSILON,
            "disabled labels retain full contrast"
        );
        let border = appearance::colour(palette.border);
        let focus = appearance::colour(palette.accent);
        assert_eq!(visuals.table.outer_stroke.color, border, "table edge");
        assert_eq!(
            visuals.table.resize_stroke.map(|s| s.color),
            Some(focus),
            "resize"
        );
        assert_eq!(visuals.grid.stripe_fill, Some(visuals.window_fill), "grid");
        assert_eq!(
            visuals.ime_composition.active_underline_stroke.color, focus,
            "IME"
        );
        assert_ne!(visuals.code.stroke.color, Color32::TRANSPARENT, "code edge");
        assert_eq!(visuals.window_shadow, Shadow::NONE, "flat window");
        assert!(!visuals.image_loading_spinners, "no autonomous motion");
        assert!(
            style.spacing.interact_size.min_elem() >= 48.0,
            "touch targets"
        );
    }
}
