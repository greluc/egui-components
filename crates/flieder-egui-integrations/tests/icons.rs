//! The shared artwork supplies standalone monochrome glyphs.

#![cfg(feature = "icons")]

use std::fs;
use std::path::Path;

use flieder_egui_integrations::icons;

#[test]
fn shared_outlines_take_the_current_ink_at_multiple_scales() -> Result<(), String> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../flieder-egui/assets/tabler");
    let mut count = 0;
    for file in fs::read_dir(directory).map_err(|error| error.to_string())? {
        let file = file.map_err(|error| error.to_string())?.path();
        if file.extension().is_some_and(|ext| ext == "svg") {
            let bytes = fs::read(&file).map_err(|error| error.to_string())?;
            let glyph = icons::glyph(&bytes)?;
            for (size, width) in [(24.0, 24), (36.0, 36), (48.0, 48)] {
                let bitmap = glyph.rasterize(size).ok_or("Missing glyph")?.bitmap;
                assert!(!bitmap.is_color, "{file:?} must use text ink");
                assert_eq!(bitmap.image.resolution(), [width, width], "{file:?} size");
                assert!(
                    bitmap.image.pixels().iter().any(|pixel| pixel.a() > 0),
                    "{file:?} is empty"
                );
            }
            count += 1;
        }
    }
    assert!(count > 0, "expected Tabler assets");
    assert!(
        icons::glyph(b"not an SVG").is_err(),
        "reject malformed assets"
    );
    Ok(())
}
