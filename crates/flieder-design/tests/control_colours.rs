//! Host-defined control roles and their actual adjacent surfaces.

use std::error::Error;

use flieder_design::{
    ContrastError, ControlColours, Focus, Foreground, Mode, Palette, Rgb, Selection, Surface,
};

#[test]
fn light_contrast_accepts_dark_rows_and_their_own_light_ink() -> Result<(), ContrastError> {
    let palette = Palette::brand(Mode::LightContrast);
    let controls = ControlColours::new(
        Rgb::AUBERGINE,
        Rgb::BLACK,
        Focus::new(Rgb::BLACK, Rgb::WHITE),
        Selection::new(Rgb::AUBERGINE, Rgb::WHITE, Rgb::BLACK),
    );
    controls.validate(&palette)?;
    Ok(())
}

#[test]
fn each_role_is_checked_on_the_surface_where_it_is_painted() -> Result<(), Box<dyn Error>> {
    type Slot = fn(&mut ControlColours) -> &mut Rgb;

    let mut palette = Palette::brand(Mode::LightContrast);
    let controls = ControlColours::new(
        Rgb::BLACK,
        Rgb::BLACK,
        Focus::new(Rgb::BLACK, Rgb::WHITE),
        Selection::new(Rgb::BLACK, Rgb::WHITE, Rgb::BLACK),
    );
    let cases: [(Foreground, Surface, Slot); 5] = [
        (Foreground::Link, Surface::Canvas, |c| &mut c.link),
        (Foreground::Edge, Surface::Canvas, |c| &mut c.edge),
        (Foreground::Indicator, Surface::Canvas, |c| {
            &mut c.selection.indicator
        }),
        (Foreground::OnItem, Surface::Item, |c| &mut c.selection.fill),
        (Foreground::Focus, Surface::Canvas, |c| &mut c.focus.ring),
    ];
    for (ink, background, slot) in cases {
        let mut bad = controls;
        *slot(&mut bad) = Rgb::WHITE;
        let error = bad.validate(&palette).err().ok_or("missed invalid pair")?;
        assert_eq!(
            (error.foreground, error.background),
            (ink, background),
            "{error}"
        );
    }
    let mut bad = controls;
    bad.focus = Focus::new(Rgb::WHITE, Rgb::BLACK);
    let invisible_ring = bad
        .validate(&palette)
        .err()
        .ok_or("missing outer ring contrast")?;
    assert_eq!(
        invisible_ring.background,
        Surface::Canvas,
        "two-point outer ring"
    );
    let mut bad = controls;
    bad.focus.inner = Rgb::BLACK;
    palette.accent_fill = Rgb::VIOLET;
    palette.on_accent = Rgb::WHITE;
    let error = bad
        .validate(&palette)
        .err()
        .ok_or("missing inner focus contrast")?;
    assert_eq!(
        error.background,
        Surface::AccentFill,
        "focus against dark primary"
    );
    palette.warning = palette.panel;
    assert_eq!(
        controls.validate(&palette),
        palette.validate(),
        "common checks still apply"
    );
    Ok(())
}
