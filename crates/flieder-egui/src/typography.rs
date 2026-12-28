//! Opt-in Noto Sans UI typography. The host supplies script fallbacks and fixed-width fonts.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, Style, TextStyle};

use flieder_design::metrics;

/// Copyright and licence for both bundled faces.
pub const LICENCE: &str = include_str!("../assets/noto-sans/OFL.txt");
/// Name of the primary face in the proportional family.
pub const REGULAR: &str = "Noto Sans Regular";
/// Registered name of the heading face and its family.
pub const SEMIBOLD: &str = "Noto Sans SemiBold";
const REGULAR_BYTES: &[u8] = include_bytes!("../assets/noto-sans/NotoSans-Regular.ttf");
const SEMIBOLD_BYTES: &[u8] = include_bytes!("../assets/noto-sans/NotoSans-SemiBold.ttf");

/// Prepends Noto Sans to the UI families, retaining the host's fallback chain.
/// Call before passing the definitions to egui at start-up or on a font change.
pub fn install(fonts: &mut FontDefinitions) {
    for (name, data) in [(REGULAR, REGULAR_BYTES), (SEMIBOLD, SEMIBOLD_BYTES)] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(data)));
    }
    let body = fonts.families.entry(FontFamily::Proportional).or_default();
    body.retain(|name| name != REGULAR);
    body.insert(0, REGULAR.to_owned());
    let titles = std::iter::once(SEMIBOLD.to_owned())
        .chain(body.iter().skip(1).cloned())
        .collect();
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), titles);
}

/// Sets the shared size and weight scale for a style using the installed fonts.
pub fn apply(style: &mut Style) {
    for (role, size) in [
        (TextStyle::Small, metrics::SUPPORT),
        (TextStyle::Body, metrics::BODY),
        (TextStyle::Button, metrics::BODY),
    ] {
        style
            .text_styles
            .insert(role, FontId::proportional(f32::from(size)));
    }
    let heading = FontId::new(
        f32::from(metrics::HEADING),
        FontFamily::Name(SEMIBOLD.into()),
    );
    style.text_styles.insert(TextStyle::Heading, heading);
}
