//! Shared colour invariants and bindings to egui.

use egui::{Color32, CornerRadius, Style};
use egui_components::appearance;
use egui_components::design::{Mode, Palette, Rgb};

#[test]
fn application_keeps_the_hosts_font_and_maps_all_four_modes() {
    let mut style = Style::default();
    let typography = style.text_styles.clone();
    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::VIOLET);
        appearance::apply(&mut style, &palette);
        assert_eq!(
            style.visuals.dark_mode,
            mode.is_dark(),
            "{mode:?} brightness"
        );
        assert_eq!(style.text_styles, typography, "{mode:?} host fonts");
        let Rgb { red, green, blue } = palette.canvas;
        assert_eq!(
            style.visuals.panel_fill,
            Color32::from_rgb(red, green, blue),
            "{mode:?} canvas"
        );
    }
}

#[test]
fn theme_changes_preserve_host_accessibility_preferences() {
    let mut style = Style::default();
    style.visuals.text_cursor.blink = false;
    style.visuals.text_cursor.preview = true;
    style.visuals.text_cursor.stroke.width = 4.0;
    style.visuals.disabled_alpha = 1.0;
    style.visuals.image_loading_spinners = false;
    style.visuals.button_frame = false;
    style.visuals.table.striped = true;
    style.visuals.window_corner_radius = CornerRadius::same(10);
    style.visuals.menu_corner_radius = CornerRadius::same(8);
    for mode in Mode::ALL {
        appearance::apply(&mut style, &Palette::new(mode, Rgb::SKY));
        let visuals = &style.visuals;
        assert!(!visuals.text_cursor.blink, "{mode:?} cursor motion");
        assert!(visuals.text_cursor.preview, "{mode:?} cursor preview");
        assert!(
            (visuals.text_cursor.stroke.width - 4.0).abs() < f32::EPSILON,
            "{mode:?} cursor thickness"
        );
        assert!(
            (visuals.disabled_alpha - 1.0).abs() < f32::EPSILON,
            "{mode:?} opacity"
        );
        assert!(!visuals.image_loading_spinners, "{mode:?} loading motion");
        assert!(!visuals.button_frame, "{mode:?} button frames");
        assert!(visuals.table.striped, "{mode:?} table rows");
        assert_eq!(
            visuals.window_corner_radius,
            CornerRadius::same(10),
            "{mode:?} window"
        );
        assert_eq!(
            visuals.menu_corner_radius,
            CornerRadius::same(8),
            "{mode:?} menu"
        );
    }
}
