//! Cross-medium invariants for the greluc identity and adaptive layouts.

use flieder_design::{Density, Input, Mode, Palette, Profile, Rgb, Theme, Viewport};

#[test]
fn publications_share_one_heading_ink_across_all_levels() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let heading = mode.document_heading();
        assert_ne!(heading, palette.text);
        let expected_heading = if mode.is_dark() {
            Rgb::new(0xbd, 0x75, 0xff)
        } else {
            Rgb::new(0x67, 0x20, 0xb0)
        };
        assert_eq!(heading, expected_heading, "{mode:?}");
        let link = mode.document_link();
        assert_ne!(link, heading);
        assert_ne!(link, palette.text);
        let minimum = if mode.is_contrast() { 7.0 } else { 4.5 };
        for paper in [palette.canvas, palette.panel] {
            assert!(heading.contrast(paper) >= minimum, "{paper:?} in {mode:?}");
            assert!(link.contrast(paper) >= minimum, "{paper:?} in {mode:?}");
        }
    }
    assert!(Rgb::LIME.contrast(Rgb::AUBERGINE) >= 7.0);
}

#[test]
fn default_accent_survives_selection_while_documents_ignore_personal_inks() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let accent = match mode {
            Mode::Dark => Rgb::new(0xbd, 0x75, 0xff),
            Mode::DarkContrast => Rgb::new(0xc3, 0x83, 0xff),
            Mode::Light | Mode::LightContrast => Rgb::new(0x67, 0x20, 0xb0),
        };
        assert_eq!(palette.accent, accent, "{mode:?}");
        assert_eq!(palette.workspace().marker, accent);
        assert!(accent.contrast(palette.selection) >= mode.text_minimum());
        let custom = Palette::new(mode, Rgb::LIME);
        assert_eq!(custom.workspace().marker, custom.accent);
        assert_ne!(custom.accent, mode.document_heading());
    }
}

#[test]
fn export_uses_stable_mode_names_and_shared_units() {
    use flieder_design::metrics;

    assert_eq!(
        Mode::ALL.map(Mode::token_name),
        ["dark", "light", "dark-contrast", "light-contrast"],
        "token keys stay independent of locale"
    );
    assert_eq!(metrics::TRANSITION_MS, 120, "motion duration");
    assert_eq!(metrics::CONTROL_RADIUS, 2, "control corner radius");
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
fn primary_uses_paired_ink_and_status_inks_stay_distinct() {
    const MIN_SATURATION_PERCENT: u16 = 45;

    assert_eq!(Rgb::AUBERGINE, Rgb::new(0x3c, 0x1f, 0x66), "brand field");
    assert!(Rgb::WHITE.contrast(Rgb::AUBERGINE) >= 7.0, "title ink");
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let (fill, ink) = match mode {
            Mode::Dark => (Rgb::LIME, Rgb::new(0x15, 0x23, 0x05)),
            Mode::Light => (Rgb::new(0x40, 0x21, 0x6d), Rgb::WHITE),
            Mode::DarkContrast | Mode::LightContrast => (Rgb::AUBERGINE, Rgb::WHITE),
        };
        assert_eq!(
            (palette.accent_fill, palette.on_accent),
            (fill, ink),
            "{mode:?}"
        );
        assert_eq!(palette, Profile::default().palette(mode), "default profile");
        assert_eq!(
            palette,
            Theme::Violet.profile(Density::Touch).palette(mode),
            "preset"
        );
        for ink in [palette.error, palette.warning, palette.success] {
            let mut channels = [ink.red, ink.green, ink.blue];
            channels.sort_unstable();
            let [low, _, high] = channels;
            assert!(
                high > 0 && u16::from(high - low) * 100 >= u16::from(high) * MIN_SATURATION_PERCENT,
                "saturated ink {ink:?} in {mode:?}"
            );
        }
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
            if density == Density::Touch {
                Density::Comfortable
            } else {
                density
            },
            "precise input always uses a desktop size"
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

#[test]
fn brand_workspaces_use_slate_layers_and_respect_contrast_modes() {
    for (mode, canvas, panel) in [
        (
            Mode::Dark,
            Rgb::new(0x10, 0x18, 0x1e),
            Rgb::new(0x20, 0x2e, 0x39),
        ),
        (Mode::Light, Rgb::new(0xf4, 0xf6, 0xf7), Rgb::WHITE),
        (Mode::DarkContrast, Rgb::BLACK, Rgb::BLACK),
        (Mode::LightContrast, Rgb::WHITE, Rgb::WHITE),
    ] {
        let p = Palette::brand(mode);
        assert_eq!((p.canvas, p.panel), (canvas, panel), "{mode:?} workspace");
    }
}

#[test]
fn custom_violet_is_independent_of_the_named_brand() {
    for mode in Mode::ALL {
        let personal = Theme::Custom(Rgb::VIOLET).profile(Density::Comfortable);
        let explicit = Palette::new(mode, Rgb::VIOLET);
        assert_eq!(personal.palette(mode), explicit, "custom seed in {mode:?}");
        assert_ne!(
            explicit.accent_fill,
            Palette::brand(mode).accent_fill,
            "distinct actions"
        );
        let mut edited = Profile::default();
        edited.accent = Rgb::TEAL;
        assert_eq!(
            edited.palette(mode),
            Palette::new(mode, Rgb::TEAL),
            "edited profile"
        );
    }
}
