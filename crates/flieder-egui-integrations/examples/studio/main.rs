//! Flieder's offline reference host.

#[cfg(test)]
mod checks;
pub mod controls;
#[path = "../shared/devices.rs"]
pub mod devices;
pub mod handbook;
#[path = "../shared/native.rs"]
pub mod native;
pub mod report;
#[path = "../shared/sizing.rs"]
pub mod sizing;
pub mod smoke;
#[path = "../shared/snapshot.rs"]
pub mod snapshot;
pub mod studio;
pub mod theme_settings;
pub mod workspace;

use std::error::Error;

use eframe::{NativeOptions, Renderer};
use egui::ViewportBuilder;
use egui_webview::Runtime;

use crate::studio::Studio;

fn main() -> Result<(), Box<dyn Error>> {
    let _runtime = Runtime::new();
    let output = native::evidence("studio")?;
    let mut outcome = Err(String::from("The native run ended before the last capture"));
    let checking = output.is_some();
    let viewport = ViewportBuilder::default()
        .with_inner_size([1080.0, 760.0])
        .with_min_inner_size([320.0, 480.0])
        .with_transparent(cfg!(target_os = "windows"))
        .with_visible(!checking)
        .with_active(!checking);
    let options = NativeOptions {
        viewport,
        renderer: Renderer::Wgpu,
        ..NativeOptions::default()
    };
    #[cfg(target_os = "windows")]
    let options = {
        let mut configured = options;
        egui_webview::platform::win32::apply_wgpu_configuration(&mut configured.wgpu_options);
        configured
    };
    eframe::run_native(
        "Flieder · Studio",
        options,
        Box::new(|cc| {
            let check = output.map(|path| smoke::Capture::new(path, &mut outcome));
            Ok(Box::new(Studio::try_new(cc, check)?))
        }),
    )?;
    if checking {
        outcome?;
    }
    Ok(())
}
