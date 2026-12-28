//! Synchronise trusted, app-owned pages that load the Flieder token stylesheet.

use egui_webview::WebViewInstance;
use flieder_egui::design::Mode;

/// Applies a resolved mode after loading or changing a local page without replacing its DOM.
/// The host must check the page identity and process command errors in the next response.
pub fn apply_mode(page: &mut WebViewInstance, mode: Mode) {
    let name = mode.token_name();
    page.evaluate_script(format!("document.documentElement.dataset.mode = '{name}'"));
}
