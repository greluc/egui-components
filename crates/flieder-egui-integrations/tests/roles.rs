//! Integration colours across all Flieder modes.

#![cfg(feature = "dock")]

use egui::Style;
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::{Density, Motion, appearance};
use flieder_egui_integrations::dock;

#[test]
fn docked_tabs_keep_text_legible_and_respect_touch_targets() {
    for mode in Mode::ALL {
        let palette = Palette::new(mode, Rgb::VIOLET);
        let mut style = Style::default();
        appearance::apply(&mut style, &palette);
        appearance::layout(&mut style, Density::Touch, Motion::Reduced);
        let dock = dock::style(&style);
        assert!(
            dock.tab_bar.height >= style.spacing.interact_size.y,
            "{mode:?} tab height"
        );
        assert_eq!(
            dock.tab.focused.text_color,
            appearance::colour(palette.text),
            "{mode:?} tab colour"
        );
    }
}
