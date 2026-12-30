//! Shared UI scale with host-supplied fonts or optional Noto Sans data.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

use egui::{FontDefinitions, FontFamily, FontId, Style, TextStyle};

use flieder_design::metrics;

/// Copyright and licence for both bundled faces.
#[cfg(feature = "noto-sans")]
pub const LICENCE: &str = include_str!("../assets/noto-sans/OFL.txt");
/// Name of the primary face in the proportional family.
pub const REGULAR: &str = "Noto Sans Regular";
/// Registered name of the heading face and its family.
pub const SEMIBOLD: &str = "Noto Sans SemiBold";
#[cfg(feature = "noto-sans")]
const REGULAR_BYTES: &[u8] = include_bytes!("../assets/noto-sans/NotoSans-Regular.ttf");
#[cfg(feature = "noto-sans")]
const SEMIBOLD_BYTES: &[u8] = include_bytes!("../assets/noto-sans/NotoSans-SemiBold.ttf");

/// Prepends Noto Sans to the UI families, retaining the host's fallback chain.
/// Call before passing the definitions to egui at start-up or on a font change.
#[cfg(feature = "noto-sans")]
pub fn install(fonts: &mut FontDefinitions) {
    use std::sync::Arc;

    use egui::FontData;

    for (name, data) in [(REGULAR, REGULAR_BYTES), (SEMIBOLD, SEMIBOLD_BYTES)] {
        fonts
            .font_data
            .entry(name.to_owned())
            .or_insert_with(|| Arc::new(FontData::from_static(data)));
    }
    set_families(fonts, REGULAR, SEMIBOLD);
}

/// A requested face is absent from the host's font definitions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MissingFace(String);

impl Display for MissingFace {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "Missing font data for {}", self.0)
    }
}

impl Error for MissingFace {}

/// Prepends existing face names to the shared families without embedding font data.
/// Register both faces and the proportional fallbacks before calling this function.
///
/// # Errors
///
/// Returns the first missing face and leaves all definitions unchanged.
pub fn install_host(
    fonts: &mut FontDefinitions,
    regular: &str,
    semibold: &str,
) -> Result<(), MissingFace> {
    for name in [regular, semibold] {
        if !fonts.font_data.contains_key(name) {
            return Err(MissingFace(name.to_owned()));
        }
    }
    set_families(fonts, regular, semibold);
    Ok(())
}

fn set_families(fonts: &mut FontDefinitions, regular: &str, semibold: &str) {
    let body = fonts.families.entry(FontFamily::Proportional).or_default();
    body.retain(|name| name != regular);
    body.insert(0, regular.to_owned());
    let titles = std::iter::once(semibold.to_owned())
        .chain(
            body.iter()
                .skip(1)
                .filter(|name| *name != semibold)
                .cloned(),
        )
        .collect();
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), titles);
}

/// Resolves the heading family at the current body size, including host scaling.
#[must_use]
pub fn semibold(style: &Style) -> FontId {
    FontId::new(
        TextStyle::Body.resolve(style).size,
        TextStyle::Heading.resolve(style).family,
    )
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
