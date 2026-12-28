//! Cross-medium invariants for the greluc identity and adaptive layouts.

use flieder_design::{Density, Input, Mode, Palette, Rgb, Viewport};

#[test]
fn export_uses_stable_mode_names_and_shared_units() {
    use flieder_design::metrics;

    assert_eq!(
        Mode::ALL.map(Mode::token_name),
        ["dark", "light", "dark-contrast", "light-contrast"],
        "token keys stay independent of locale"
    );
    assert_eq!(metrics::TRANSITION_MS, 120, "motion duration");
    assert_eq!(metrics::CONTROL_RADIUS, 6, "control corner radius");
    assert_eq!(
        metrics::FOCUS_GAP + metrics::FOCUS_WIDTH,
        3,
        "reserved focus space"
    );
    assert_eq!(
        [metrics::SUPPORT, metrics::BODY, metrics::HEADING],
        [12, 14, 20],
        "UI type"
    );
}

#[test]
fn brand_ink_and_primary_actions_keep_the_same_identity() {
    assert_eq!(Rgb::AUBERGINE, Rgb::new(0x3c, 0x1f, 0x66), "brand field");
    assert!(Rgb::WHITE.contrast(Rgb::AUBERGINE) >= 7.0, "title ink");
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        assert_eq!(palette.accent_fill, Rgb::VIOLET, "primary in {mode:?}");
        assert_eq!(palette.on_accent, Rgb::WHITE, "title ink in {mode:?}");
        assert_eq!(palette.validate(), Ok(()), "all roles in {mode:?}");
    }
}

#[test]
fn input_and_available_space_are_independent() {
    for (density, target) in [
        (Density::Compact, 28.0),
        (Density::Comfortable, 36.0),
        (Density::Touch, 48.0),
    ] {
        assert_eq!(
            density.for_input(Input::Precise),
            density,
            "explicit density"
        );
        assert_eq!(density.for_input(Input::Touch), Density::Touch, "hybrid");
        assert!((density.target() - target).abs() < f32::EPSILON, "size");
    }
    for (width, expected) in [
        (f32::NAN, Viewport::Compact),
        (f32::INFINITY, Viewport::Compact),
        (-1.0, Viewport::Compact),
        (320.0, Viewport::Compact),
        (599.5, Viewport::Compact),
        (600.0, Viewport::Medium),
        (839.5, Viewport::Medium),
        (840.0, Viewport::Expanded),
        (1199.5, Viewport::Expanded),
        (1200.0, Viewport::Large),
        (1599.5, Viewport::Large),
        (1600.0, Viewport::Wide),
        (5120.0, Viewport::Wide),
    ] {
        assert_eq!(Viewport::from_width(width), expected, "{width} points");
    }
}

#[test]
fn extra_panes_need_content_and_room_after_scaling() {
    assert_eq!(
        Viewport::columns(320.0, 400.0, 16.0, 3),
        1,
        "wrap the main pane"
    );
    assert_eq!(Viewport::columns(840.0, 413.0, 16.0, 2), 1, "long copy");
    assert_eq!(Viewport::columns(840.0, 412.0, 16.0, 2), 2, "exact fit");
    assert_eq!(Viewport::columns(5120.0, 412.0, 16.0, 2), 2, "two tasks");
    assert_eq!(
        Viewport::columns(5120.0, 300.0, 12.0, 9),
        3,
        "three regions"
    );
    assert_eq!(Viewport::columns(5120.0, 300.0, 12.0, 0), 0, "no content");
    assert_eq!(
        Viewport::columns(1234.0, 0.0, -1.0, 2),
        1,
        "invalid dimensions"
    );
}
