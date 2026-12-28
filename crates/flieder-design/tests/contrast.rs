//! Verify opaque sRGB roles across accents, modes and input extremes.

use flieder_design::{Mode, Palette, Rgb};

#[test]
fn contrast_matches_the_srgb_endpoints() {
    assert_eq!(Rgb::WHITE.contrast(Rgb::BLACK), 21.0);
    assert_eq!(Rgb::VIOLET.contrast(Rgb::VIOLET), 1.0);
    let orange = Rgb::new(231, 126, 35);
    assert!((orange.contrast(Rgb::WHITE) - 2.835).abs() < 0.001);
}

#[test]
fn all_supported_surfaces_keep_text_and_edges_legible() {
    for mode in Mode::ALL {
        let minimum = mode.text_minimum();
        for seed in [
            Rgb::VIOLET,
            Rgb::SKY,
            Rgb::ORANGE,
            Rgb::TEAL,
            Rgb::BLACK,
            Rgb::WHITE,
            Rgb::new(120, 120, 120),
            Rgb::new(255, 0, 255),
        ] {
            let p = Palette::new(mode, seed);
            for surface in [p.canvas, p.panel, p.control, p.selection] {
                for ink in [p.text, p.secondary, p.accent, p.warning, p.error, p.success] {
                    assert!(
                        ink.contrast(surface) >= minimum,
                        "{mode:?} {seed:?} {ink:?} on {surface:?}"
                    );
                }
                assert!(
                    p.border.contrast(surface) >= 3.0,
                    "{mode:?} border on {surface:?}"
                );
            }
            assert!(
                p.on_accent.contrast(p.accent_fill) >= minimum,
                "{mode:?} {seed:?} action"
            );
        }
    }
}

#[test]
fn seed_changes_do_not_recolour_semantic_states() {
    for mode in Mode::ALL {
        let a = Palette::new(mode, Rgb::ORANGE);
        let b = Palette::new(mode, Rgb::VIOLET);
        assert_ne!(a.accent, b.accent);
        assert_eq!(
            (a.error, a.warning, a.success),
            (b.error, b.warning, b.success)
        );
    }
}

#[test]
fn the_violet_action_retains_its_deep_fill() {
    for mode in Mode::ALL {
        let p = Palette::new(mode, Rgb::VIOLET);
        assert_eq!(p.accent_fill, Rgb::VIOLET);
        assert_eq!(p.on_accent, Rgb::WHITE);
    }
}
