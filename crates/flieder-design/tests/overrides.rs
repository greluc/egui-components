//! Contracts for product surfaces and colour overrides.

use std::error::Error;

use flieder_design::{Density, Foreground, Mode, Palette, Rgb, Surface, Surfaces, Theme};

type ColourSlot = fn(&mut Palette) -> &mut Rgb;

const SURFACES: [(Surface, ColourSlot); 4] = [
    (Surface::Canvas, |p| &mut p.canvas),
    (Surface::Panel, |p| &mut p.panel),
    (Surface::Control, |p| &mut p.control),
    (Surface::Selection, |p| &mut p.selection),
];

const FOREGROUNDS: [(Foreground, ColourSlot); 7] = [
    (Foreground::Text, |p| &mut p.text),
    (Foreground::Secondary, |p| &mut p.secondary),
    (Foreground::Accent, |p| &mut p.accent),
    (Foreground::Warning, |p| &mut p.warning),
    (Foreground::Error, |p| &mut p.error),
    (Foreground::Success, |p| &mut p.success),
    (Foreground::Border, |p| &mut p.border),
];

#[test]
fn detects_each_individually_failing_surface_pair() -> Result<(), Box<dyn Error>> {
    let grey = Rgb::new(64, 64, 64);
    let ink = Rgb::new(128, 128, 128);
    let mut baseline = Palette::new(Mode::Dark, Rgb::WHITE);
    for (_, slot) in SURFACES {
        *slot(&mut baseline) = Rgb::BLACK;
    }
    for (surface, surface_slot) in SURFACES {
        let mut valid = baseline;
        *surface_slot(&mut valid) = grey;
        valid.validate()?;
        for (role, ink_slot) in FOREGROUNDS {
            let mut changed = valid;
            *ink_slot(&mut changed) = ink;
            let failure = changed
                .validate()
                .err()
                .ok_or("missed invalid colour pair")?;
            assert_eq!(failure.foreground, role, "foreground on {surface:?}");
            assert_eq!(failure.background, surface, "background under {role:?}");
            let minimum = if role == Foreground::Border { 3.0 } else { 4.5 };
            assert!(
                (failure.minimum - minimum).abs() < f64::EPSILON,
                "{failure}"
            );
            assert!(
                (failure.actual - ink.contrast(grey)).abs() < f64::EPSILON,
                "{failure}"
            );
        }
    }
    Ok(())
}

#[test]
fn primary_action_is_checked_before_rounding_in_every_mode() -> Result<(), Box<dyn Error>> {
    for mode in Mode::ALL {
        let mut palette = Palette::new(mode, Rgb::BLACK);
        palette.on_accent = Rgb::new(116, 116, 116);
        let failure = palette
            .validate()
            .err()
            .ok_or("accepted borderline action")?;
        assert_eq!(failure.foreground, Foreground::OnAccent, "{mode:?}");
        assert_eq!(failure.background, Surface::AccentFill, "{mode:?}");
        assert!(failure.actual > 4.49 && failure.actual < 4.5, "{failure}");
        assert!(
            (failure.minimum - mode.text_minimum()).abs() < f64::EPSILON,
            "{failure}"
        );
    }
    Ok(())
}

#[test]
fn default_surfaces_preserve_every_preset() -> Result<(), Box<dyn Error>> {
    for theme in Theme::BUILT_INS {
        let profile = theme.profile(Density::Comfortable);
        for mode in Mode::ALL {
            let palette = profile.palette_with_surfaces(mode, Surfaces::for_mode(mode))?;
            assert_eq!(palette, profile.palette(mode), "{theme:?} in {mode:?}");
        }
    }
    Ok(())
}

#[test]
fn sky_can_keep_a_product_canvas_and_an_explicit_selection() -> Result<(), Box<dyn Error>> {
    let profile = Theme::Sky.profile(Density::Comfortable);
    let mut surfaces = Surfaces::for_mode(Mode::Dark);
    surfaces.canvas = Rgb::new(0x12, 0x20, 0x2d);
    let selected = Rgb::new(0x26, 0x32, 0x4a);
    surfaces.selection = Some(selected);
    let palette = profile.palette_with_surfaces(Mode::Dark, surfaces)?;
    assert_eq!(palette.canvas, surfaces.canvas, "product canvas");
    assert_eq!(palette.selection, selected, "product selection");
    assert_eq!(palette.accent_fill, Rgb::SKY, "unmodified primary action");
    surfaces.selection = Some(Rgb::WHITE);
    let failure = profile
        .palette_with_surfaces(Mode::Dark, surfaces)
        .err()
        .ok_or("accepted white selection")?;
    assert_eq!(failure.background, Surface::Selection, "{failure}");
    Ok(())
}

#[test]
fn selection_participates_in_accent_resolution() -> Result<(), Box<dyn Error>> {
    let profile = Theme::Violet.profile(Density::Compact);
    let mut surfaces = Surfaces::for_mode(Mode::Dark);
    let selected = Rgb::new(64, 64, 64);
    surfaces.selection = Some(selected);
    let original = profile.palette(Mode::Dark);
    let adjusted = profile.palette_with_surfaces(Mode::Dark, surfaces)?;
    let minimum = Mode::Dark.text_minimum();
    assert!(
        original.accent.contrast(selected) < minimum,
        "fixture should require a new accent"
    );
    assert!(
        adjusted.accent.contrast(selected) >= minimum,
        "readable selection"
    );
    assert_eq!(
        adjusted.accent_fill, original.accent_fill,
        "independent fill"
    );
    Ok(())
}

#[test]
fn automatic_selection_uses_the_supplied_control_and_custom_seed() -> Result<(), Box<dyn Error>> {
    let seed = Rgb::new(0x60, 0x30, 0x70);
    let profile = Theme::Custom(seed).profile(Density::Comfortable);
    let mut surfaces = Surfaces::for_mode(Mode::Dark);
    surfaces.control = Rgb::new(0x10, 0x20, 0x30);
    let palette = profile.palette_with_surfaces(Mode::Dark, surfaces)?;
    let selection = Rgb::new(0x1a, 0x22, 0x38);
    assert_eq!(
        palette.selection, selection,
        "selection derived from the control"
    );
    assert_ne!(palette.accent, seed, "dark seed needs a lighter foreground");
    assert_eq!(palette.accent_fill, seed, "primary action retains the seed");

    surfaces.control = Rgb::new(64, 64, 64);
    let white = Theme::Custom(Rgb::WHITE).profile(Density::Comfortable);
    let failure = white
        .palette_with_surfaces(Mode::Dark, surfaces)
        .err()
        .ok_or("accepted an illegible automatic selection")?;
    assert_eq!(failure.background, Surface::Selection, "{failure}");
    Ok(())
}
