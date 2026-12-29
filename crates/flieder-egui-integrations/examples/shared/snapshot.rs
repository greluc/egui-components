//! One asynchronous readback from the native renderer.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use egui::{ColorImage, Context};
use image::ColorType;

pub(super) struct Snapshot(Arc<OnceLock<Arc<ColorImage>>>);

impl Snapshot {
    pub(super) fn request(ctx: &Context) -> Self {
        let snapshot = Self(Arc::new(OnceLock::new()));
        let capture = Arc::clone(&snapshot.0);
        ctx.request_screenshot(move |image| {
            capture.get_or_init(|| image);
        });
        snapshot
    }

    pub(super) fn save(&self, path: &Path) -> Result<bool, String> {
        let Some(image) = self.0.get() else {
            return Ok(false);
        };
        let width = u32::try_from(image.width()).map_err(|e| e.to_string())?;
        let height = u32::try_from(image.height()).map_err(|e| e.to_string())?;
        image::save_buffer(path, image.as_raw(), width, height, ColorType::Rgba8)
            .map_err(|e| e.to_string())?;
        Ok(true)
    }
}
