//! Shared colour invariants and bindings to egui.

use egui::{Color32, Style};
use egui_components::appearance;
use egui_components::design::{Mode, Palette, Rgb};

#[test]
fn application_keeps_the_hosts_font_and_maps_all_four_modes() {
    let mut style = Style::default();
    let typography = style.text_styles.clone();
    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::VIOLET);
        appearance::apply(&mut style, &palette);
        assert_eq!(style.visuals.dark_mode, mode.is_dark());
        assert_eq!(style.text_styles, typography);
        let Rgb { red, green, blue } = palette.canvas;
        assert_eq!(
            style.visuals.panel_fill,
            Color32::from_rgb(red, green, blue)
        );
    }
}
