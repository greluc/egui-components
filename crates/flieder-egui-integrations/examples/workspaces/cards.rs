use egui::{Frame, Id, Margin, RichText, Ui};
use flieder_egui::collections::{Collection, Column};
use flieder_egui::design::metrics;
use flieder_egui::icons::Icon;
use flieder_egui::inputs::Slider;
use flieder_egui::navigation::{Bar, Event, Item, Priority};
use flieder_egui::responsive::Toolbar;
use flieder_egui::workspace::{self, Pane};
use flieder_egui::{Action, Field, progress};

use crate::diagram;
use crate::gallery::Gallery;

pub(super) const CARS: [[&str; 5]; 8] = [
    ["BR 64", "64 289", "DB", "Roco", "62200"],
    ["BR 212", "212 084-8", "DB", "Brawa", "70026"],
    ["BR 218", "218 217-8", "DB", "Märklin", "39187"],
    ["BR E 10", "E 10 1266", "DB", "Piko", "51813"],
    ["Köf II", "323 628-4", "DB", "Lenz", "30150"],
    ["VT 798", "798 652-9", "DB", "Roco", "52630"],
    ["V 60", "V 60 108", "DB", "Piko", "52820"],
    ["V 100", "V 100 1041", "DB", "Brawa", "70030"],
];

pub(super) const PARTS: [[&str; 5]; 7] = [
    ["G1", "55201", "24", "24", "–"],
    ["R2", "55212", "12", "8", "4"],
    ["W1", "55220", "3", "3", "–"],
    ["W2", "55221", "2", "2", "–"],
    ["Flex", "55209", "6", "4", "2"],
    ["P1", "55280", "2", "2", "–"],
    ["W4", "55271", "5", "5", "–"],
];

pub(super) const fn titles(app: &Gallery, pane: Pane) -> (&'static str, &'static str) {
    let labels = match (app.task, pane) {
        (0, Pane::List) => [("Gleisplan", "Ebenen"), ("Track plan", "Layers")],
        (0, _) => [("Inspektor", "Prüfung"), ("Inspector", "Checks")],
        (1, Pane::List) => [("Bildfahrplan", "Zugfolge"), ("Timetable", "Trains")],
        (1, _) => [("Zugdetails", "Halte"), ("Train", "Stops")],
        (2, Pane::List) => [("Stückliste", "Bauabschnitte"), ("Parts", "Sections")],
        (2, _) => [("Baufortschritt", "Einkauf"), ("Progress", "Purchases")],
        (3, Pane::List) => [("Fahrzeuge", "Zuggarnituren"), ("Vehicles", "Sets")],
        (3, _) => [("Decoder", "Wartung"), ("Decoder", "Service")],
        (_, Pane::List) => [("Stellwerk", "Meldungen"), ("Control", "Messages")],
        _ => [("Fahrregler", "Funktionen"), ("Throttle", "Functions")],
    };
    let [de, en] = labels;
    if app.english { en } else { de }
}

pub(super) fn show(ui: &mut Ui, app: &mut Gallery, pane: Pane, selected_tab: usize) {
    if pane == Pane::Inspector || selected_tab != 0 {
        Frame::new().inner_margin(14).show(ui, |ui| {
            if pane == Pane::Inspector {
                inspector(ui, app, selected_tab);
            } else {
                alternative(ui, app);
            }
        });
    } else {
        Frame::new()
            .inner_margin(Margin::symmetric(metrics::PANEL_INSET, 6))
            .show(ui, |ui| commands(ui, app));
        if matches!(app.task, 2 | 3) {
            table(ui, app);
        } else if ui.available_width() < egui::TextStyle::Body.resolve(ui.style()).size * 26.0 {
            alternative(ui, app);
        } else {
            diagram::show(ui, app);
        }
    }
}

fn commands(ui: &mut Ui, app: &mut Gallery) {
    let id = Id::unique(("tools", app.task));
    let pause = if app.paused {
        app.text("Fortsetzen", "Resume")
    } else {
        "Pause"
    };
    let actions = match app.task {
        0 => vec![
            Item::command(1, app.text("Auswahl", "Select")).icon(Icon::Select),
            Item::command(2, app.text("Gleis", "Track")).icon(Icon::Add),
            Item::command(3, "100 %")
                .group_start()
                .icon(Icon::ZoomToFit),
        ],
        1 => vec![
            Item::command(4, pause).priority(Priority::Primary),
            Item::command(5, "1×").icon(Icon::Expand),
        ],
        2 => vec![
            Item::command(6, "Lindenau").icon(Icon::Expand),
            Item::command(7, app.text("Drucken", "Print"))
                .group_start()
                .icon(Icon::Print),
            Item::command(8, "Export")
                .priority(Priority::Primary)
                .icon(Icon::Export),
        ],
        3 => vec![
            Item::command(9, app.text("Hinzufügen", "Add"))
                .priority(Priority::Primary)
                .icon(Icon::Add),
            Item::command(10, app.text("Importieren", "Import")),
            Item::command(11, app.text("Löschen", "Delete"))
                .priority(Priority::Destructive)
                .icon(Icon::Delete),
        ],
        _ => vec![Item::command(12, "Lindenau").icon(Icon::Expand)],
    };
    let mut toolbar = Toolbar::new(ui, id);
    if app.task == 3 {
        toolbar.group(id.with("filter"), 350.0, |ui| {
            let label = app.text("Suche", "Search");
            let field = Field::search(ui, id.with("query"), label, &mut app.query).side_label();
            if ui.add(field).changed() {
                let query = app.query.to_lowercase();
                let rows = CARS
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.iter().any(|v| v.to_lowercase().contains(&query)))
                    .map(|(i, _)| i);
                if let Err(error) = app.cars.set_rows(rows) {
                    app.note = error.to_string();
                }
            }
        });
    }
    let bar = Bar::new(id.with("bar"), app.text("Werkzeuge", "Tools"), &actions);
    match toolbar.commands(bar, app.text("Weitere Aktionen", "More actions")) {
        Some(Event::Activate(4)) => app.paused = !app.paused,
        Some(Event::Activate(_)) => {
            app.note = app
                .text(
                    "Simulation · Befehl ausgewählt",
                    "Simulation · Command selected",
                )
                .to_owned();
        }
        Some(Event::RequestConfirmation(_)) => {
            app.note = app
                .text(
                    "Löschen erfordert Bestätigung",
                    "Deletion requires confirmation",
                )
                .to_owned();
        }
        _ => {}
    }
    let _layout = toolbar.finish();
}

fn table(ui: &mut Ui, app: &mut Gallery) {
    let label = titles(app, Pane::List).0;
    let labels = match (app.task, app.english) {
        (2, false) => ["Bauteil", "Artikelnr.", "Bedarf", "Bestand", "Fehlt"],
        (2, true) => ["Part", "Item", "Required", "Stock", "Shortfall"],
        (_, false) => ["Name", "Betriebsnummer", "Bahn", "Hersteller", "Artikelnr."],
        (_, true) => ["Name", "Number", "Railway", "Maker", "Item"],
    };
    let mut columns = labels.map(|name| {
        Column::new(name).sortable(
            app.text("Aufsteigend", "Ascending"),
            app.text("Absteigend", "Descending"),
        )
    });
    if app.task == 3 {
        match columns[1].try_weight(1.5) {
            Ok(number) => columns[1] = number,
            Err(error) => {
                ui.label(error.to_string());
                return;
            }
        }
    } else {
        for column in columns.iter_mut().skip(2) {
            *column = column.numeric();
        }
    }
    let table = Collection::table(Id::unique(("table", app.task)), label, &columns)
        .cell_navigation()
        .selected_description(app.text("Ausgewählt", "Selected"));
    let (state, data) = if app.task == 2 {
        (&mut app.parts, PARTS.as_slice())
    } else {
        (&mut app.cars, CARS.as_slice())
    };
    let text = |key: usize, index: usize| {
        data.get(key)
            .and_then(|row| row.get(index))
            .copied()
            .unwrap_or_default()
    };
    let result = table.show(ui, state, text);
    if let Some(sort) = result.sort {
        state.sort_by(sort, |a, b| {
            text(*a, sort.column).cmp(text(*b, sort.column))
        });
    }
}

fn alternative(ui: &mut Ui, app: &Gallery) {
    ui.heading(titles(app, Pane::List).1);
    let lines = match app.task {
        0 => ["0 · H0", "1 · 1 420 mm", "2 · 1 580 mm"],
        1 => [
            "08:08 · N 421 · Lindenau",
            "08:11 · G 82 · Westfeld",
            "08:20 · Ü 14 · Nordheim",
        ],
        2 => ["Lindenau · 8/12", "Westfeld · 2/5", "Nordheim · 0/4"],
        3 => ["N 421 · BR 212", "G 82 · BR 218", "Ü 14 · V 60"],
        _ => ["08:08 · N 421", "08:09 · G 82", "Simulation"],
    };
    for line in lines {
        ui.label(line);
    }
}

fn inspector(ui: &mut Ui, app: &mut Gallery, selected_tab: usize) {
    if selected_tab == 1 && app.task != 3 {
        ui.heading(titles(app, Pane::Inspector).1);
        let message = match app.task {
            0 => app.text("Keine Fehler", "No errors"),
            1 => "Lindenau 08:11 · Westfeld 08:16",
            2 => "4 × R2 · 2 × Flex",
            _ => app.text("Licht · Ton", "Lights · Sound"),
        };
        ui.label(message);
        return;
    }
    match app.task {
        0 => {
            workspace::title(ui, app.text("Gleis 1", "Track 1"), "Lindenau");
            workspace::section(
                ui,
                app.text("Geometrie", "Geometry"),
                &[
                    (app.text("Länge", "Length"), "1 420 mm"),
                    (app.text("Steigung", "Gradient"), "0 %"),
                    (app.text("Winkel", "Angle"), "0°"),
                ],
            );
            workspace::section(
                ui,
                "Position",
                &[
                    (app.text("Ebene", "Layer"), "0"),
                    (app.text("Höhe", "Height"), "0 mm"),
                ],
            );
        }
        1 => {
            workspace::title(ui, "N 421", "BR 212");
            workspace::section(
                ui,
                app.text("Aktueller Halt", "Current stop"),
                &[
                    (app.text("Bahnhof", "Station"), "Lindenau"),
                    (app.text("Gleis", "Track"), "1"),
                    (app.text("Abfahrt", "Departs"), "08:11"),
                ],
            );
            workspace::section(
                ui,
                app.text("Nächster Halt", "Next stop"),
                &[
                    (app.text("Bahnhof", "Station"), "Westfeld"),
                    (app.text("Ankunft", "Arrives"), "08:16"),
                ],
            );
        }
        2 => {
            ui.heading(app.text("Gleisbau", "Track laying"));
            progress::show(
                ui,
                8.0 / 12.0,
                app.text("8 von 12 Aufgaben", "8 of 12 tasks"),
            );
            workspace::section(
                ui,
                app.text("Material", "Materials"),
                &[
                    (app.text("Bedarf", "Required"), "54"),
                    (app.text("Vorhanden", "Available"), "48"),
                    (app.text("Fehlen", "Missing"), "6"),
                ],
            );
            workspace::section(
                ui,
                app.text("Nächste Aufgabe", "Next task"),
                &[("W4", app.text("Einpassen", "Fit"))],
            );
        }
        3 => vehicle(ui, app, selected_tab),
        _ => throttle(ui, app),
    }
}

fn vehicle(ui: &mut Ui, app: &Gallery, selected_tab: usize) {
    let mut selected = app.cars.selected();
    let count = app.cars.selected().count();
    let Some(row) = selected.next().and_then(|key| CARS.get(key)) else {
        ui.label(app.text("Keine Auswahl", "No selection"));
        return;
    };
    let value = |vehicle: &[&'static str; 5]| {
        let [name, _, _, maker, _] = *vehicle;
        if selected_tab == 0 {
            name.split_whitespace().last().unwrap_or(name)
        } else if maker == "Brawa" {
            "2027-01-15"
        } else {
            "2027-03-01"
        }
    };
    let first = value(row);
    let common = selected
        .filter_map(|key| CARS.get(key))
        .all(|vehicle| value(vehicle) == first);
    let detail = if common {
        first
    } else {
        app.text("Verschieden", "Mixed")
    };
    let [name, number, railway, _, _] = *row;
    if count > 1 {
        workspace::title(
            ui,
            &format!("{} {}", count, app.text("Fahrzeuge", "vehicles")),
            app.text("Mehrfachauswahl", "Multiple selection"),
        );
    } else {
        workspace::title(ui, name, number);
    }
    let caption = titles(app, Pane::Inspector);
    workspace::section(
        ui,
        if selected_tab == 0 {
            caption.0
        } else {
            caption.1
        },
        &[
            (app.text("Bahn", "Railway"), railway),
            (app.text("Protokoll", "Protocol"), "DCC"),
            (
                if selected_tab == 0 {
                    app.text("Adresse", "Address")
                } else {
                    app.text("Termin", "Date")
                },
                detail,
            ),
        ],
    );
}

fn throttle(ui: &mut Ui, app: &mut Gallery) {
    workspace::title(ui, "BR 212", "N 421 · 212");
    let id = Id::unique("speed");
    let step = (app.speed * 1.26).round();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("{:.0} %", app.speed)).heading());
        ui.label(format!("{} {step:.0} / 126", app.text("Stufe", "Step")));
    });
    ui.add_enabled_ui(app.powered, |ui| {
        if let Some(value) = Slider::new(id, app.text("Geschwindigkeit", "Speed"), app.scale)
            .external_labels()
            .length(ui.available_width())
            .touch_thumb()
            .show(ui, app.speed, |n| format!("{n:.0} %"))
        {
            app.speed = value;
        }
    });
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(Action::new(id.with("stop"), app.text("Stopp", "Stop")))
            .clicked()
        {
            app.loco_stop();
        }
        ui.add(Action::new(
            id.with("forward"),
            app.text("Vorwärts", "Forward"),
        ));
    });
}
