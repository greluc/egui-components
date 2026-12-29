//! Flieder's offline reference host.

#[cfg(test)]
mod checks;
pub mod controls;
pub mod handbook;
pub mod report;
pub mod smoke;
pub mod studio;
pub mod theme_settings;
pub mod workspace;

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use eframe::{NativeOptions, Renderer};
use egui::ViewportBuilder;
use egui_webview::Runtime;

use crate::studio::Studio;

fn main() -> Result<(), Box<dyn Error>> {
    let _runtime = Runtime::new();
    let mut args = env::args_os().skip(1);
    let output = match (args.next(), args.next(), args.next()) {
        (None, None, None) => None,
        (Some(flag), Some(path), None) if flag == "--evidence" => {
            fs::create_dir(&path)?;
            Some(PathBuf::from(path))
        }
        _ => return Err("Usage: studio [--evidence NEW_DIRECTORY]".into()),
    };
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
