//! Protected host artwork uses local contrast without changing the controls.

use egui::{Event, Id, Modifiers, PointerButton, Rect, Shape, Vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette, Rgb, SymbolInk};
use flieder_egui::{Density, Motion, appearance, first_presses, symbol};

const GREY: Rgb = Rgb::new(0x7f, 0x7f, 0x7f);
const LIGHT: Rgb = Rgb::new(0x99, 0x99, 0x99);
const DARK: Rgb = Rgb::new(0x5f, 0x5f, 0x5f);

#[test]
fn a_backing_is_only_used_when_both_host_inks_fail() -> Result<(), String> {
    let inks = [LIGHT, DARK];
    let direct = SymbolInk::resolve(Rgb::BLACK, inks, Rgb::WHITE).ok_or("direct")?;
    let alternate = SymbolInk::resolve(Rgb::WHITE, inks, Rgb::BLACK).ok_or("alternate")?;
    assert_eq!((direct.ink(), direct.backing()), (LIGHT, None), "preferred");
    assert_eq!(
        (alternate.ink(), alternate.backing()),
        (DARK, None),
        "other approved colour"
    );
    let local = SymbolInk::resolve(GREY, inks, Rgb::BLACK).ok_or("backing")?;
    assert_eq!(
        (local.ink(), local.backing()),
        (LIGHT, Some(Rgb::BLACK)),
        "local"
    );
    assert!(
        SymbolInk::resolve(GREY, inks, GREY).is_none(),
        "no silent substitute"
    );
    Ok(())
}

#[test]
fn the_local_patch_never_changes_the_hit_target_or_delays_the_first_press() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut (Rgb, usize)| {
            let mut palette = Palette::brand(Mode::LightContrast);
            palette.canvas = GREY;
            palette.control = GREY;
            palette.selection = GREY;
            appearance::complete(ui.style_mut(), &palette, Density::Touch, Motion::Reduced);
            let before = ui.style().clone();
            let response = symbol::button(ui, Id::unique("mark"), "Capture");
            assert!(response.is_ok(), "named button");
            if let Ok(button) = response
                && let Some(ink) = SymbolInk::resolve(GREY, [state.0, DARK], Rgb::BLACK)
            {
                let square = Rect::from_center_size(button.rect.center(), Vec2::splat(24.0));
                symbol::paint(ui.painter(), square, ink, |painter, colour| {
                    painter.circle_filled(square.center(), 8.0, colour);
                });
                state.1 += first_presses(ui, &button);
            }
            assert_eq!(ui.style(), &before, "no surrounding colour changes");
        },
        (Rgb::BLACK, 0),
    );
    let target = host.get_by_label("Capture").rect();
    assert!(
        target.width() >= 48.0 && target.height() >= 48.0,
        "full target"
    );
    host.state_mut().0 = LIGHT;
    host.run();
    let expected = Rect::from_center_size(target.center(), Vec2::splat(24.0));
    assert!(host.output().shapes.iter().any(|clip|matches!(&clip.shape,Shape::Rect(rect) if rect.rect==expected && rect.fill==appearance::colour(Rgb::BLACK) && clip.clip_rect==expected)),"only behind artwork");
    assert_eq!(host.get_by_label("Capture").rect(), target, "unchanged");
    for pressed in [true, false] {
        host.event(Event::PointerButton {
            pos: target.min + Vec2::splat(5.0),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        host.run();
        assert_eq!(host.state().1, 1, "first press outside the artwork");
    }
}
