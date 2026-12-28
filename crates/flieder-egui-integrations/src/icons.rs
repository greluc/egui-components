//! Monochrome outline artwork supplied by the host.

use egui_extras::SvgGlyph;

/// Prepares an SVG as an em-square, text-tinted glyph for a host-owned private-use character.
/// Install its rasteriser once and keep the character out of accessible names and editable text.
///
/// # Errors
/// Returns the parser error when the supplied artwork is invalid.
pub fn glyph(svg: &[u8]) -> Result<SvgGlyph, String> {
    Ok(SvgGlyph::from_bytes(svg)?
        .with_color(false)
        .with_advance(1.0))
}
