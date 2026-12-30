use egui::{Align, Frame, Id, Layout, Margin, RichText, Ui};
use flieder_egui::icons::{Icon, IconSize, Turn};
use flieder_egui::segmented::{self, Kind, Segment};
use flieder_egui::{Action, typography, workspace};

use crate::{Gallery, cards, diagram};

pub(super) const TRAINS: [&str; 3] = ["N 421", "G 82", "Ü 14"];
pub(super) const LENGTHS: [&str; 3] = ["1 420 mm", "1 560 mm", "1 130 mm"];
const TRACKS: [&str; 3] = ["Gleis 1", "Gleis 2", "Gleis 3"];
const TRACKS_EN: [&str; 3] = ["Track 1", "Track 2", "Track 3"];

pub(super) fn track(app: &Gallery) -> &'static str {
    let names = if app.english { TRACKS_EN } else { TRACKS };
    names.get(app.track).copied().unwrap_or_default()
}

pub(super) fn headline(ui: &mut Ui, app: &mut Gallery) {
    let (kicker, title) = match app.task {
        0 => (
            app.text(
                "Planen   /   Bahnhof Lindenau",
                "Plan   /   Lindenau station",
            ),
            app.text("Gleisplan", "Track plan"),
        ),
        1 => (
            app.text(
                "Simulieren   /   Fahrplan · Werktage",
                "Simulate   /   Weekday service",
            ),
            app.text("Bildfahrplan", "Timetable"),
        ),
        2 => (
            app.text("Bauen   /   Bauabschnitt 01", "Build   /   Phase 01"),
            app.text("Stückliste", "Parts list"),
        ),
        3 => (
            app.text("Verwalten   /   Lindenau", "Manage   /   Lindenau"),
            app.text("Fahrzeugbestand", "Rolling stock"),
        ),
        _ => (
            app.text(
                "Betreiben   /   Stellbereich 01",
                "Operate   /   Control area 01",
            ),
            app.text("Stellwerk", "Signal box"),
        ),
    };
    let width = if app.task == 3 { 735.0 } else { 302.0 };
    workspace::headline(ui, &kicker.to_uppercase(), title, width, |ui| {
        if app.task == 3 {
            cards::tools(ui, app);
            return;
        }
        let filters = [
            app.text("Alle Bauteile", "All parts"),
            app.text("Nur Fehlbestand", "Shortages only"),
        ];
        let (selected, labels): (usize, &[&str]) = match app.task {
            0 => (app.track, if app.english { &TRACKS_EN } else { &TRACKS }),
            1 => (app.train, &TRAINS),
            2 => (app.parts_filter, &filters),
            _ => (app.route, &["N 421", "G 82"]),
        };
        let options: Vec<_> = labels
            .iter()
            .enumerate()
            .map(|(index, name)| Segment::new(index, name))
            .collect();
        let chosen = ui
            .with_layout(Layout::right_to_left(Align::Center), |ui| {
                segmented::show(
                    ui,
                    Id::unique(("choice", app.task)),
                    title,
                    Kind::Text,
                    selected,
                    &options,
                )
            })
            .inner;
        if let Some(choice) = chosen {
            match app.task {
                0 => app.track = choice,
                1 => app.train = choice,
                2 => app.parts_filter = choice,
                _ => app.route = choice,
            }
        }
    });
}

pub(super) fn label(ui: &mut Ui, icon: Icon, name: &str) {
    let (area, _) = ui.allocate_exact_size(egui::Vec2::splat(21.0), egui::Sense::hover());
    if let Err(error) = icon.paint(ui, area.center(), IconSize::Medium, Turn::Upright) {
        ui.label(error);
    }
    let mut font = typography::semibold(ui.style());
    font.size *= 1.125;
    ui.label(RichText::new(name).font(font));
}

pub(super) fn heading(ui: &mut Ui, app: &Gallery) -> bool {
    let (icon, meta) = match app.task {
        0 => (Icon::Measure, app.text("Ebene 0 · Spur H0", "Level 0 · H0")),
        1 => (
            Icon::Record,
            app.text("Modellzeit · 08:08 Uhr", "Model time · 08:08"),
        ),
        2 => (
            Icon::Layers,
            app.text("Gleisbau · Ebene 0", "Track laying · Level 0"),
        ),
        _ => (
            Icon::Settings,
            app.text("Stellbereich 01 · Simulation", "Area 01 · Simulation"),
        ),
    };
    let title = if app.task == 1 {
        "Nordheim – Südbach"
    } else {
        app.text("Bahnhof Lindenau", "Lindenau station")
    };
    let mut toggle = false;
    Frame::new()
        .inner_margin(Margin::symmetric(10, 2))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.set_min_height(48.0);
                label(ui, icon, title);
                let mut end = |ui: &mut Ui| {
                    if app.task == 1 {
                        let pause = if app.paused {
                            app.text("Fortsetzen", "Resume")
                        } else {
                            "Pause"
                        };
                        toggle = ui.add(Action::new(Id::unique("pause"), pause)).clicked();
                    }
                    ui.label(RichText::new(meta).weak());
                };
                if ui.available_width() > 360.0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), end);
                } else {
                    end(ui);
                }
            });
        });
    toggle
}

pub(super) fn plot(ui: &mut Ui, app: &mut Gallery) {
    let (caption, legend) = match app.task {
        0 => (
            format!(
                "{} · {} · {}",
                track(app),
                LENGTHS.get(app.track).copied().unwrap_or_default(),
                app.text("Ebene 0", "Level 0")
            ),
            app.text("Raster 10 mm", "10 mm grid"),
        ),
        1 => (
            format!(
                "{} · {}",
                TRAINS.get(app.train).copied().unwrap_or_default(),
                [
                    "Nordheim – Südbach",
                    "Südbach – Nordheim",
                    "Nordheim – Westfeld"
                ]
                .get(app.train)
                .copied()
                .unwrap_or_default()
            ),
            app.text("3 Züge · 4 Stationen", "3 trains · 4 stops"),
        ),
        _ => (
            format!(
                "{} · {} {}",
                TRAINS.get(app.route).copied().unwrap_or_default(),
                app.text("Gleis", "Track"),
                app.route + 1
            ),
            app.text("2 Züge · 4 Weichen", "2 trains · 4 points"),
        ),
    };
    let id = Id::unique(("diagram", app.task));
    let mut toggle = false;
    workspace::panel(
        ui,
        id,
        |ui| toggle = heading(ui, app),
        |ui| {
            let height = (ui.available_height() - ui.spacing().item_spacing.y - 34.0).max(265.0);
            diagram::show(ui, app, height, &caption);
            ui.horizontal_wrapped(|ui| {
                workspace::diagram_caption(ui, &caption);
                if ui.available_width() > 220.0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(12.0);
                        ui.label(RichText::new(legend).weak());
                    });
                } else {
                    ui.label(legend);
                }
            });
        },
    );
    if toggle {
        app.paused = !app.paused;
    }
}
