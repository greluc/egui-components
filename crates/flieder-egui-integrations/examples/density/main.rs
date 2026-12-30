//! Live density controls and reproducible native review queue captures.

pub mod capture;
#[cfg(test)]
mod checks;
#[path = "../shared/devices.rs"]
pub mod devices;
pub mod document;
#[path = "../shared/native.rs"]
pub mod native;
pub mod queue;
#[path = "../shared/sizing.rs"]
pub mod sizing;
#[path = "../shared/snapshot.rs"]
pub mod snapshot;

use std::error::Error;

use eframe::{App, Frame as AppFrame, NativeOptions, Renderer};
use egui::{CentralPanel, Context, Frame, ScrollArea, Ui, ViewportBuilder};

use crate::capture::Capture;
use crate::queue::Queue;

struct Review<'report> {
    queue: Queue,
    capture: Option<Capture<'report>>,
}

impl App for Review<'_> {
    fn logic(&mut self, ctx: &Context, _frame: &mut AppFrame) {
        if let Some(run) = &self.capture {
            run.prepare(ctx, &mut self.queue);
        }
        ctx.all_styles_mut(|style| self.queue.apply(style));
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut AppFrame) {
        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                Frame::new()
                    .inner_margin(16)
                    .show(ui, |ui| self.queue.show(ui));
            });
        });
        if let Some(run) = &mut self.capture {
            run.advance(ui.ctx());
        } else {
            self.queue.size.observe(ui.ctx());
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = native::evidence("density")?;
    let checking = output.is_some();
    let mut outcome = Err(String::from("Missing native frame"));
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([840.0, 760.0])
            .with_min_inner_size([320.0, 400.0])
            .with_visible(!checking)
            .with_active(!checking),
        renderer: Renderer::Wgpu,
        ..NativeOptions::default()
    };
    eframe::run_native(
        "Flieder · Control size",
        options,
        Box::new(|cc| {
            native::install(&cc.egui_ctx);
            Ok(Box::new(Review {
                queue: Queue::default(),
                capture: output.map(|path| Capture::new(path, &mut outcome)),
            }))
        }),
    )?;
    if checking {
        outcome?;
    }
    Ok(())
}
