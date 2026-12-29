//! Common start-up for the offline native examples.

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use egui::{Context, FontDefinitions};
use flieder_egui::{appearance, typography};

pub(super) fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    typography::install(&mut fonts);
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(typography::apply);
    appearance::install(ctx);
}

pub(super) fn evidence(example: &str) -> Result<Option<PathBuf>, Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (None, None, None) => Ok(None),
        (Some(flag), Some(path), None) if flag == "--evidence" => {
            fs::create_dir(&path)?;
            Ok(Some(PathBuf::from(path)))
        }
        _ => Err(format!("Usage: {example} [--evidence NEW_DIRECTORY]").into()),
    }
}
