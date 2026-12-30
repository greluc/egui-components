//! Ordered snapshots at one native window size and display scale.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use egui::{Context, ViewportCommand};
use flieder_egui::design::{Capabilities, DensityPreference};

use crate::queue::Queue;
use crate::snapshot::Snapshot;

const SAMPLES: [(DensityPreference, &str); 3] = [
    (DensityPreference::Compact, "compact.png"),
    (DensityPreference::Comfortable, "comfortable.png"),
    (DensityPreference::Touch, "touch.png"),
];

pub(super) struct Capture<'report> {
    remaining: &'static [(DensityPreference, &'static str)],
    path: PathBuf,
    settled: bool,
    frame: Option<Snapshot>,
    start: Instant,
    report: &'report mut Result<(), String>,
}

impl<'report> Capture<'report> {
    pub(super) fn new(path: PathBuf, report: &'report mut Result<(), String>) -> Self {
        Self {
            remaining: &SAMPLES,
            path,
            settled: false,
            frame: None,
            start: Instant::now(),
            report,
        }
    }

    pub(super) fn prepare(&self, ctx: &Context, queue: &mut Queue) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        if let Some((saved, _)) = self.remaining.first() {
            queue.size.devices = Capabilities::Hybrid;
            queue.size.saved = *saved;
        }
    }

    pub(super) fn advance(&mut self, ctx: &Context) {
        match self.capture(ctx) {
            Ok(false) => ctx.request_repaint(),
            outcome => {
                *self.report = outcome.map(|_| ());
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn capture(&mut self, ctx: &Context) -> Result<bool, String> {
        if self.start.elapsed() > Duration::from_secs(30) {
            return Err("Timed out waiting for a native screenshot".to_owned());
        }
        let Some(((_, name), remaining)) = self.remaining.split_first() else {
            return Ok(true);
        };
        if !self.settled {
            self.settled = true;
            return Ok(false);
        }
        let Some(frame) = &self.frame else {
            self.frame = Some(Snapshot::request(ctx));
            return Ok(false);
        };
        if frame.save(&self.path.join(name))? {
            self.remaining = remaining;
            self.settled = false;
            self.frame = None;
        }
        Ok(self.remaining.is_empty())
    }
}
