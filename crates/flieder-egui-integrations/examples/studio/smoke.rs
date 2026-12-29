//! Four-mode native page and renderer checks.

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use egui::{ColorImage, Context, ViewportCommand};
use flieder_egui::design::{Mode, Palette, Rgb, Theme};
use image::ColorType;

use crate::handbook::Handbook;

const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy)]
struct Sample {
    mode: Mode,
    theme: Theme,
    name: &'static str,
}

impl Sample {
    const fn brand(mode: Mode) -> Self {
        Self {
            mode,
            theme: Theme::Violet,
            name: mode.token_name(),
        }
    }

    const fn personal(seed: Rgb, name: &'static str) -> Self {
        Self {
            mode: Mode::Dark,
            theme: Theme::Custom(seed),
            name,
        }
    }
}

enum Stage {
    Page,
    Layout,
    Capture(Arc<OnceLock<Arc<ColorImage>>>),
}

pub(super) struct Capture<'report> {
    remaining: &'static [Sample],
    current: Sample,
    start: Instant,
    stage: Stage,
    path: PathBuf,
    report: &'report mut Result<(), String>,
}

impl<'report> Capture<'report> {
    pub(super) fn new(path: PathBuf, report: &'report mut Result<(), String>) -> Self {
        const SAMPLES: [Sample; 6] = [
            Sample::personal(Rgb::TEAL, "custom-teal"),
            Sample::personal(Rgb::ORANGE, "custom-orange"),
            Sample::brand(Mode::Dark),
            Sample::brand(Mode::Light),
            Sample::brand(Mode::DarkContrast),
            Sample::brand(Mode::LightContrast),
        ];
        let [first, remaining @ ..] = &SAMPLES;
        Self {
            current: *first,
            start: Instant::now(),
            remaining,
            stage: Stage::Page,
            path,
            report,
        }
    }

    pub(super) const fn mode(&self) -> Mode {
        self.current.mode
    }

    pub(super) const fn theme(&self) -> Theme {
        self.current.theme
    }

    pub(super) const fn show_page(&self) -> bool {
        matches!(self.stage, Stage::Page)
    }

    pub(super) fn finish(&mut self, ctx: &Context, result: Result<(), String>) {
        *self.report = result;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    pub(super) fn advance(&mut self, ctx: &Context, page: &Handbook) -> Result<(), String> {
        if self.start.elapsed() > TIMEOUT {
            return Err(format!(
                "Timed out in {:?}, {} reported {:?}",
                self.current.name,
                page.backend(),
                page.observation()
            ));
        }
        let name = self.current.name;
        match &self.stage {
            Stage::Page if page.matches(&Palette::new(self.mode(), self.theme().accent())) => {
                let observation = page.observation().ok_or("Missing page response")?;
                let record = format!(
                    "{} at {} pixels per point\n{observation}\n",
                    page.backend(),
                    ctx.pixels_per_point()
                );
                fs::write(self.path.join(format!("{name}.txt")), record)
                    .map_err(|e| e.to_string())?;
                self.stage = Stage::Layout;
            }
            Stage::Layout => {
                let snapshot = Arc::new(OnceLock::new());
                let capture = Arc::clone(&snapshot);
                ctx.request_screenshot(move |image| {
                    capture.get_or_init(|| image);
                });
                self.stage = Stage::Capture(snapshot);
            }
            Stage::Capture(capture) => {
                if let Some(image) = capture.get() {
                    let width = u32::try_from(image.width()).map_err(|e| e.to_string())?;
                    let height = u32::try_from(image.height()).map_err(|e| e.to_string())?;
                    image::save_buffer(
                        self.path.join(format!("{name}.png")),
                        image.as_raw(),
                        width,
                        height,
                        ColorType::Rgba8,
                    )
                    .map_err(|e| e.to_string())?;
                    if let Some((next, remaining)) = self.remaining.split_first() {
                        self.current = *next;
                        self.remaining = remaining;
                        self.stage = Stage::Page;
                    } else {
                        self.finish(ctx, Ok(()));
                    }
                }
            }
            Stage::Page => {}
        }
        Ok(())
    }
}
