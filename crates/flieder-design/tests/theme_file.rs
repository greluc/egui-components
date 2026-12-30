//! Theme files independent of a window system.

#![cfg(feature = "theme-file")]

use std::error::Error;

use flieder_design::{Mode, Palette, Rgb, ThemeFile};

#[test]
fn load_all_modes_and_keep_the_original_seed() -> Result<(), Box<dyn Error>> {
    let theme = ThemeFile::load("examples/harbour.theme.toml")?;
    assert_eq!(theme.id(), "harbour");
    assert_eq!(theme.name(), "Harbour");
    assert_eq!(theme.accent(), Rgb::TEAL);
    for mode in Mode::ALL {
        let palette = theme.palette(mode);
        assert_eq!(palette.mode, mode, "mode");
        theme.controls(mode).validate(palette)?;
    }
    let dark = theme.palette(Mode::Dark);
    assert_eq!(dark.canvas, Rgb::new(0x12, 0x13, 0x14));
    assert_eq!(theme.controls(Mode::Dark).edge, Rgb::new(0xa3, 0x8c, 0xd3));
    assert_eq!(theme.palette(Mode::LightContrast).accent_fill, Rgb::BLACK);
    Ok(())
}

#[test]
fn malformed_roles_and_one_bad_mode_reject_the_whole_candidate() {
    for suffix in [
        "[dark]\ntext = \"#14121B\"",
        "[dark]\ncanavs = \"#BBCCDD\"",
        "[light]\ntext = \"#00847855\"",
        "[light-contrast]\nitem-fill = \"#000000\"\nitem-ink = \"#000000\"",
        "[unknown]\ncanvas = \"#FFFFFF\"",
        "name = \"Again\"",
    ] {
        let text = format!(
            "schema = 1\nid = \"example\"\nname = \"Example\"\naccent = \"#007161\"\n{suffix}"
        );
        assert!(ThemeFile::parse(&text).is_err(), "rejected {suffix}");
    }
    assert!(
        ThemeFile::load("examples/not-a-file.toml").is_err(),
        "missing"
    );
}

#[test]
fn personal_violet_files_keep_their_own_actions_and_backgrounds() -> Result<(), Box<dyn Error>> {
    let source = "schema = 1\nid = \"personal\"\nname = \"Personal\"\naccent = \"#58279C\"";
    let personal = ThemeFile::parse(source)?;
    for mode in Mode::ALL {
        assert_eq!(
            *personal.palette(mode),
            Palette::new(mode, Rgb::VIOLET),
            "file in {mode:?}"
        );
    }
    assert_eq!(
        personal.palette(Mode::Dark).canvas,
        Rgb::new(20, 18, 27),
        "inherited canvas"
    );
    let explicit = ThemeFile::parse(&format!(
        "{source}\n[dark]\ncanvas = \"#101010\"\naccent-fill = \"#ffffff\"\non-accent = \"#000000\""
    ))?;
    let dark = explicit.palette(Mode::Dark);
    assert_eq!(dark.canvas, Rgb::new(16, 16, 16), "personal canvas");
    assert_eq!(
        (dark.accent_fill, dark.on_accent),
        (Rgb::WHITE, Rgb::BLACK),
        "personal action"
    );
    Ok(())
}
