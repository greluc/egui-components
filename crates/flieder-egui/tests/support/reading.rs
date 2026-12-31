use egui::epaint::text::{
    FontPriority, GlyphBitmap, GlyphRasterizer, GlyphRasterizerRequest, RasterizedGlyph,
};
use egui::{Color32, ColorImage};

// A separate face for spaces splits the shaping runs even on a host without script fonts.
/// Supplies deterministic advances for words and spaces.
pub fn split_fonts(ctx: &egui::Context) {
    let raster = |request: &GlyphRasterizerRequest<'_>| RasterizedGlyph {
        bitmap: GlyphBitmap {
            image: ColorImage::filled([1, 1], Color32::WHITE),
            offset_px: egui::Vec2::ZERO,
            is_color: false,
        },
        advance_px: request.font_size_px / 2.0,
    };
    ctx.add_glyph_rasterizer(
        GlyphRasterizer::new("space", move |request| {
            (request.cluster == " ").then(|| raster(request))
        })
        .with_priority(FontPriority::Highest),
    );
    ctx.add_glyph_rasterizer(GlyphRasterizer::new("fallback", move |request| {
        Some(raster(request))
    }));
}
