//! Personal colours on a trusted local page retain system and print overrides.

#![cfg(all(
    feature = "webview",
    any(target_os = "windows", target_os = "macos", target_os = "linux")
))]

use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui_integrations::webview;

#[test]
fn web_pages_follow_individual_role_changes_within_each_mode() {
    for mode in Mode::ALL {
        let mut palette = Palette::brand(mode);
        let initial = webview::palette_css(&palette);
        assert!(
            initial.contains(if mode == Mode::Dark {
                "--flieder-primary-hover: #C5F789;"
            } else {
                "--flieder-primary-hover: #522E81;"
            }),
            "primary state"
        );
        assert_eq!(
            initial.matches("--flieder-").count(),
            24,
            "all workspace roles"
        );
        palette.accent = Rgb::new(0x10, 0x7d, 0xfe);
        let css = webview::palette_css(&palette);
        assert_ne!(css, initial, "refresh the same mode {mode:?}");
        assert!(
            css.contains("@media screen and (forced-colors: none)"),
            "preserve print and forced colours in {mode:?}"
        );
        assert!(
            css.contains("--flieder-accent: #107DFE;")
                && css.contains("--flieder-nav-marker: #107DFE;"),
            "map the resolved link colour in {mode:?}"
        );
    }
}
