//! Live changes to the complete egui style.

use egui::Style;
use flieder_egui::design::{ContrastError, Mode, Palette, Rgb};
use flieder_egui::{Density, Motion, appearance};

#[test]
fn switching_packs_replaces_all_paint_roles_without_resetting_input() -> Result<(), ContrastError> {
    let density = Density::Touch;
    let motion = Motion::Reduced;
    let mut style = Style::default();
    style.visuals.text_cursor.blink = false;
    let initial = style.clone();
    for mode in Mode::ALL {
        let brand = appearance::brand(&mut style, mode, density, motion);
        let mut first = Palette::new(mode, Rgb::TEAL);
        first.panel = if mode.is_dark() {
            Rgb::new(0x12, 0x13, 0x14)
        } else {
            Rgb::new(0xfa, 0xfa, 0xfa)
        };
        for palette in [first, Palette::new(mode, Rgb::SKY), brand] {
            palette.validate()?;
            appearance::complete(&mut style, &palette, density, motion);
            let mut fresh = initial.clone();
            appearance::complete(&mut fresh, &palette, density, motion);
            assert_eq!(style.visuals, fresh.visuals, "stale roles in {mode:?}");
            let paint = &style.visuals;
            let panel = Some(appearance::colour(palette.panel));
            let edge = appearance::colour(palette.accent);
            assert_eq!(paint.grid.stripe_fill, panel, "grid in {mode:?}");
            assert_eq!(paint.table.stripe_fill, panel, "table in {mode:?}");
            assert_eq!(
                paint.table.resize_stroke.map(|s| s.color),
                Some(edge),
                "resize in {mode:?}"
            );
            assert_eq!(
                paint.ime_composition.active_underline_stroke.color, edge,
                "IME in {mode:?}"
            );
            assert_eq!(
                paint.code.stroke.color,
                appearance::colour(palette.border),
                "code edge"
            );
            assert!(!paint.image_loading_spinners, "respect reduced motion");
            assert!(!paint.text_cursor.blink, "keep the host cursor");
            assert_eq!(style.text_styles, initial.text_styles, "keep host type");
        }
    }
    Ok(())
}
