use std::error::Error;

use egui::{Align, Frame, Id, Layout, Margin, Ui};
use flieder_egui::collections::{Selection, State};
use flieder_egui::design::{ControlRole, Mode, Palette};
use flieder_egui::icons::{Icon, IconSize, Turn};
use flieder_egui::inputs::Scale;
use flieder_egui::navigation::{Bar, Event, Item, MenuSpace};
use flieder_egui::workspace::{self, Details, Pane};
use flieder_egui::{Action, ControlLayout, Density, Motion, ViewTheme, appearance};

use crate::cards;

pub(super) struct Gallery {
    pub(super) task: usize,
    pub(super) english: bool,
    pub(super) paused: bool,
    pub(super) powered: bool,
    pub(super) speed: f64,
    pub(super) scale: Scale,
    pub(super) query: String,
    pub(super) cars: State<usize>,
    pub(super) parts: State<usize>,
    pub(super) note: String,
    details: Details,
    tabs: [usize; 2],
    mode: Mode,
    density: Density,
}

impl Gallery {
    pub(super) fn new(mode: Mode) -> Result<Self, Box<dyn Error>> {
        let mut cars = State::new(Selection::Multiple);
        cars.set_rows(0..cards::CARS.len())?;
        cars.set_selected(1, true);
        let mut parts = State::new(Selection::Single);
        parts.set_rows(0..cards::PARTS.len())?;
        parts.set_selected(1, true);
        Ok(Self {
            task: 0,
            english: false,
            paused: false,
            powered: true,
            speed: 0.0,
            scale: Scale::try_new(0.0..=100.0, 1.0)?,
            query: String::new(),
            cars,
            parts,
            note: String::new(),
            details: Details::default(),
            tabs: [0, 0],
            mode,
            density: Density::Comfortable,
        })
    }

    pub(super) const fn text<'a>(&self, de: &'a str, en: &'a str) -> &'a str {
        if self.english { en } else { de }
    }

    pub(super) const fn palette(&self) -> Palette {
        Palette::brand(self.mode)
    }

    pub(super) const fn with_density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub(super) fn show(&mut self, ui: &mut Ui) {
        let view = ViewTheme::new(self.palette(), self.density, Motion::Reduced);
        view.apply(ui.style_mut());
        ui.painter().rect_filled(
            ui.content_rect(),
            0.0,
            appearance::colour(view.palette.canvas),
        );
        let compact = Self::compact(ui);
        if !compact {
            let gap = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            self.menu(ui);
            ui.spacing_mut().item_spacing.y = gap;
        }
        crate::guard::show(ui, self, compact);
    }

    pub(super) fn compact(ui: &Ui) -> bool {
        ui.available_height() < 400.0
            || ui.available_width() < 500.0
            || ui.text_style_height(&egui::TextStyle::Body) > 32.0
    }

    pub(super) const fn functions(&self) -> bool {
        self.tabs[1] == 1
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

    pub(super) fn menu(&mut self, ui: &mut Ui) {
        let names = if self.english {
            ["File", "Edit", "Track", "Drawing", "View", "Help"]
        } else {
            [
                "Datei",
                "Bearbeiten",
                "Gleis",
                "Zeichnung",
                "Ansicht",
                "Hilfe",
            ]
        };
        let entries = [
            vec![Item::command(
                12,
                self.text("Beispiel zurücksetzen", "Reset example"),
            )],
            vec![Item::command(
                13,
                self.text("Fahrzeuge verwalten", "Manage vehicles"),
            )],
            vec![Item::command(14, self.text("Gleisplan", "Track plan"))],
            vec![Item::command(15, self.text("Bildfahrplan", "Timetable"))],
            vec![
                Item::command(10, self.text("Sprache wechseln", "Switch language")),
                Item::command(11, self.text("Farbmodus wechseln", "Change colour mode")),
                Item::check(
                    17,
                    self.text("Touch-Bedienung", "Touch controls"),
                    self.density == Density::Touch,
                ),
            ],
            vec![Item::command(
                16,
                self.text("Über die Galerie", "About this gallery"),
            )],
        ];
        let titles: Vec<_> = names
            .into_iter()
            .zip(&entries)
            .enumerate()
            .map(|(key, (label, items))| Item::submenu(key, label, items))
            .collect();
        let space = MenuSpace {
            available: ui.available_size(),
            fixed_height: 110.0,
            content_height: 48.0,
        };
        let menu = Bar::new(Id::unique("main"), self.text("Menü", "Menu"), &titles);
        match menu.responsive_menu_bar(ui, space) {
            Some(Event::Activate(12)) => match Self::new(self.mode) {
                Ok(mut initial) => {
                    initial.english = self.english;
                    initial.density = self.density;
                    *self = initial;
                }
                Err(error) => self.note = error.to_string(),
            },
            Some(Event::Activate(13)) => self.select(3),
            Some(Event::Activate(14)) => self.select(0),
            Some(Event::Activate(15)) => self.select(1),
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
            Some(Event::Activate(17)) => {
                self.density = if self.density == Density::Touch {
                    Density::Comfortable
                } else {
                    Density::Touch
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

    fn select(&mut self, task: usize) {
        self.task = task;
        self.tabs = [0, 0];
        self.details = Details::default();
        self.note.clear();
    }

    pub(super) fn work(&mut self, ui: &mut Ui) {
        let labels = if self.english {
            ["Plan", "Simulate", "Build", "Manage", "Operate"]
        } else {
            ["Planen", "Simulieren", "Bauen", "Verwalten", "Betreiben"]
        };
        let icons = [
            Icon::Measure,
            Icon::Record,
            Icon::Layers,
            Icon::Grid,
            Icon::Settings,
        ];
        let tabs: Vec<_> = labels
            .into_iter()
            .zip(icons)
            .enumerate()
            .map(|(key, (label, icon))| Item::tab(key, label).icon(icon))
            .collect();
        let bar = Bar::new(
            Id::unique("tasks"),
            self.text("Arbeitsbereiche", "Workspaces"),
            &tabs,
        );
        if let Some(Event::Select(task)) = bar.tabs(ui, self.task) {
            self.select(task);
        }
        let height = (ui.available_height()
            - ui.spacing().item_spacing.y
            - ui.text_style_height(&egui::TextStyle::Body)
            - 12.0)
            .max(240.0);
        Frame::new()
            .inner_margin(Margin::symmetric(10, 0))
            .show(ui, |ui| {
                ui.set_height(height);
                let mut details = std::mem::take(&mut self.details);
                details.show(
                    ui,
                    Id::unique(("panes", self.task)),
                    self.text("Details", "Details"),
                    self.text("Zurück zur Liste", "Back to list"),
                    |ui, pane| self.panel(ui, pane),
                );
                self.details = details;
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
            .fill(workspace::colours(ui).header)
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                let line = egui::vec2(
                    ui.available_width(),
                    ui.text_style_height(&egui::TextStyle::Body),
                );
                ui.set_min_width(line.x);
                ui.allocate_ui_with_layout(line, Layout::left_to_right(Align::Center), |ui| {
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

    fn panel(&mut self, ui: &mut Ui, pane: Pane) {
        let id = Id::unique((self.task, pane));
        let titles = cards::titles(self, pane);
        let index = usize::from(pane == Pane::Inspector);
        let Some(mut selected_tab) = self.tabs.get(index).copied() else {
            return;
        };
        let mut choice = None;
        let current = selected_tab;
        let more = self.text("Panelaktionen", "Panel actions");
        workspace::panel(
            ui,
            id,
            |ui| {
                let tabs = [Item::tab(0, titles.0), Item::tab(1, titles.1)];
                let bar = Bar::new(id.with("tabs"), titles.0, &tabs);
                let layout = ControlLayout::new(ui, ControlRole::PanelTab);
                let action = Action::flat(id.with("more"), "").accessible_name(more);
                let (event, ()) = bar.panel_tabs_with(ui, selected_tab, action.width(ui), |ui| {
                    let button = ui.add(action).on_hover_text(more);
                    let centre = layout.surface(button.rect).center();
                    if let Err(error) =
                        Icon::MoreActions.paint(ui, centre, IconSize::Medium, Turn::Upright)
                    {
                        ui.label(error);
                    }
                    egui::Popup::menu(&button).show(|ui| {
                        for (key, label) in <[&str; 2]>::from(titles).into_iter().enumerate() {
                            if ui
                                .add(Action::flat(id.with(("entry", key)), label))
                                .clicked()
                            {
                                choice = Some(key);
                                ui.close();
                            }
                        }
                    });
                });
                if let Some(Event::Select(key)) = event {
                    selected_tab = key;
                }
            },
            |ui| {
                cards::show(ui, self, pane, current);
            },
        );
        if let Some(slot) = self.tabs.get_mut(index) {
            *slot = choice.unwrap_or(selected_tab);
        }
    }
}
