//! Synchronise trusted, app-owned pages that load the Flieder token stylesheet.

use std::fmt::{self, Display, Formatter};

use egui_webview::WebViewInstance;
use flieder_egui::design::{Mode, Palette};

const SHEET: &str = "style[data-flieder-palette]";

/// Restores the token stylesheet for a mode and removes the personal palette.
/// The host must check the page identity and process command errors in the next response.
pub fn apply_mode(page: &mut WebViewInstance, mode: Mode) {
    let name = mode.token_name();
    page.evaluate_script(format!(
        "document.querySelector('{SHEET}')?.remove(); document.documentElement.dataset.mode = '{name}';"
    ));
}

/// Returns screen-only CSS for an initial `<style data-flieder-palette>` on a local page.
/// Set the root's `data-mode` to the palette's mode and load the common token stylesheet.
#[must_use]
pub fn palette_css(palette: &Palette) -> String {
    ScreenPalette(palette).to_string()
}

/// Sets a local page's mode and colours without resetting its input or scroll position.
/// Call after loading the trusted page and whenever its resolved palette changes.
pub fn apply_palette(page: &mut WebViewInstance, palette: &Palette) {
    let name = palette.mode.token_name();
    let css = ScreenPalette(palette);
    page.evaluate_script(format!(
        "(() => {{
            const sheet = document.querySelector('{SHEET}') ?? document.createElement('style');
            sheet.dataset.fliederPalette = '';
            sheet.textContent = '{css}';
            if (!sheet.isConnected) document.head.append(sheet);
            document.documentElement.dataset.mode = '{name}';
        }})();"
    ));
}

struct ScreenPalette<'a>(&'a Palette);

impl Display for ScreenPalette<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let palette = self.0;
        // Only fixed role names and hex digits cross the script boundary.
        let roles = [
            ("canvas", palette.canvas),
            ("panel", palette.panel),
            ("control", palette.control),
            ("selection", palette.selection),
            ("text", palette.text),
            ("secondary", palette.secondary),
            ("border", palette.border),
            ("accent", palette.accent),
            ("accent-fill", palette.accent_fill),
            ("on-accent", palette.on_accent),
            ("warning", palette.warning),
            ("error", palette.error),
            ("success", palette.success),
        ];
        formatter.write_str("@media screen and (forced-colors: none) { :root[data-mode] {")?;
        for (role, colour) in roles {
            write!(
                formatter,
                " --flieder-{role}: #{:02X}{:02X}{:02X};",
                colour.red, colour.green, colour.blue
            )?;
        }
        formatter.write_str(" } }")
    }
}
