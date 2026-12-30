use std::error::Error;

use egui::{Align, Frame, Id, Layout, Margin, Ui};
use flieder_egui::design::{Capabilities, DensityPreference, Mode, Palette};
use flieder_egui::icons::{Icon, IconSize, Turn};
use flieder_egui::inputs::Scale;
use flieder_egui::navigation::Event;
use flieder_egui::workspace::{self, Details, Pane};
use flieder_egui::{Density, Motion, ViewTheme, appearance};

use crate::devices::Sizing;
use crate::{cards, materials, tasks, top};

pub(super) struct Gallery {
    pub(super) task: usize,
    pub(super) english: bool,
    pub(super) paused: bool,
    pub(super) powered: bool,
    pub(super) speed: f64,
    pub(super) scale: Scale,
    pub(super) track: usize,
    pub(super) train: usize,
    pub(super) route: usize,
    pub(super) parts_filter: usize,
    pub(super) fleet: cards::Fleet,
    pub(super) note: String,
    details: Details,
    mode: Mode,
    pub(super) size: Sizing,
}

impl Gallery {
    pub(super) fn new(mode: Mode) -> Result<Self, Box<dyn Error>> {
        Ok(Self {
            task: 0,
            english: false,
            paused: false,
            powered: true,
            speed: 0.0,
            scale: Scale::try_new(0.0..=100.0, 1.0)?,
            track: 0,
            train: 0,
            route: 0,
            parts_filter: 0,
            fleet: cards::Fleet::default(),
            note: String::new(),
            details: Details::default(),
            mode,
            size: Sizing::default(),
        })
    }

    pub(super) const fn text<'a>(&self, de: &'a str, en: &'a str) -> &'a str {
        if self.english { en } else { de }
    }

    pub(super) const fn palette(&self) -> Palette {
        Palette::brand(self.mode)
    }

    pub(super) const fn with_density(mut self, density: Density) -> Self {
        self.size.devices = Capabilities::Hybrid;
        self.size.saved = DensityPreference::fixed(density);
        self
    }

    pub(super) fn show(&mut self, ui: &mut Ui) {
        let view = ViewTheme::new(self.palette(), self.size.density(), Motion::Reduced);
        view.apply(ui.style_mut());
        ui.painter().rect_filled(
            ui.content_rect(),
            0.0,
            appearance::colour(view.palette.canvas),
        );
        let compact = Self::compact(ui);
        crate::guard::show(ui, self, compact);
        crate::filters::dialog(ui, self);
        self.size.observe(ui.ctx());
    }

    pub(super) fn compact(ui: &Ui) -> bool {
        ui.available_height() < 400.0
            || ui.available_width() < 500.0
            || ui.text_style_height(&egui::TextStyle::Body) > 32.0
    }

    pub(super) fn loco_stop(&mut self) {
        self.speed = 0.0;
        self.note = self.text("Lok angehalten", "Locomotive stopped").to_owned();
    }

    pub(super) fn stop(&mut self) {
        self.speed = 0.0;
        self.paused = true;
        self.note = self
            .text("Simulation angehalten", "Simulation stopped")
            .to_owned();
    }

    pub(super) fn navigate(&mut self, event: Option<Event<usize>>) {
        match event {
            Some(Event::Select(task)) => self.select(task),
            Some(Event::Activate(12)) => match Self::new(self.mode) {
                Ok(mut initial) => {
                    initial.english = self.english;
                    initial.size = self.size;
                    *self = initial;
                }
                Err(error) => self.note = error.to_string(),
            },
            Some(Event::Activate(16)) => {
                self.note = self
                    .text(
                        "Flieder · Fünf simulierte Arbeitsbereiche",
                        "Flieder · Five simulated workspaces",
                    )
                    .to_owned();
            }
            Some(Event::Activate(10)) => {
                self.english = !self.english;
                self.note.clear();
            }
            Some(Event::Activate(17)) if self.size.devices == Capabilities::Hybrid => {
                self.size.saved = if self.size.density() == Density::Touch {
                    DensityPreference::Comfortable
                } else {
                    DensityPreference::Automatic
                };
            }
            Some(Event::Activate(11)) => {
                self.mode = Mode::ALL
                    .into_iter()
                    .cycle()
                    .skip_while(|m| *m != self.mode)
                    .nth(1)
                    .unwrap_or(Mode::Dark);
            }
            _ => {}
        }
    }

    pub(super) fn select(&mut self, task: usize) {
        self.task = task;
        self.details = Details::default();
        self.note.clear();
    }

    pub(super) fn work(&mut self, ui: &mut Ui, separate: bool) {
        if separate {
            let navigation = top::Navigation::new(self);
            let event = navigation.show(ui, None);
            self.navigate(event);
        }
        let edge = workspace::body(ui, |ui| {
            tasks::headline(ui, self);
            if self.task == 3 {
                cards::select_view(ui, self);
            }
            let status = ui.text_style_height(&egui::TextStyle::Body) + 12.0;
            let height = 2.0f32
                .mul_add(-ui.spacing().item_spacing.y, ui.available_height() - status)
                .max(420.0);
            ui.allocate_ui(egui::vec2(ui.available_width(), height), |ui| {
                self.panes(ui);
            });
            ui.max_rect().left()
        });
        let caption = if self.note.is_empty() {
            self.text(
                "Virtuelle Anlage    ·    Keine Hardware verbunden",
                "Simulation    ·    No equipment connected",
            )
        } else {
            &self.note
        };
        Frame::new()
            .fill(workspace::colours(ui).plot)
            .inner_margin(Margin::symmetric(0, 6))
            .show(ui, |ui| {
                let line = egui::vec2(
                    ui.available_width(),
                    ui.text_style_height(&egui::TextStyle::Body),
                );
                ui.set_min_width(line.x);
                ui.allocate_ui_with_layout(line, Layout::left_to_right(Align::Center), |ui| {
                    ui.add_space((edge - ui.max_rect().left()).max(0.0));
                    let size = egui::Vec2::splat(16.0);
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    if let Err(error) =
                        Icon::Information.paint(ui, rect.center(), IconSize::Small, Turn::Upright)
                    {
                        ui.label(error);
                    }
                    flieder_egui::status::show(ui, Id::unique("status"), caption);
                });
            });
    }

    fn panes(&mut self, ui: &mut Ui) {
        if self.task == 3 && self.fleet.view == cards::View::Sheet {
            cards::sheet(ui, self);
            return;
        }
        let task = self.task;
        let mut details = std::mem::take(&mut self.details);
        let mut open = false;
        details.show(
            ui,
            Id::unique(("panes", task)),
            self.text("Details", "Details"),
            self.text("Zurück zur Liste", "Back to list"),
            |ui, pane| match pane {
                Pane::List => match task {
                    2 => materials::show(ui, self),
                    3 => open = cards::show(ui, self),
                    _ => tasks::plot(ui, self),
                },
                Pane::Inspector => {
                    workspace::inspector(ui, Id::unique(("inspect", task)), |ui| match task {
                        2 => materials::inspect(ui, self),
                        3 => cards::inspect(ui, self),
                        _ => crate::inspector::show(ui, self),
                    });
                }
            },
        );
        if open {
            details.select(Pane::Inspector);
        }
        if task == self.task {
            self.details = details;
        }
    }
}
