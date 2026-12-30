use egui::{Id, Ui};
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::{Action, workspace};

use crate::vehicle::Vehicle;
use crate::{Gallery, cards::View, catalogue, illustration};

pub(super) fn show(ui: &mut Ui, app: &mut Gallery, car: Vehicle, full: bool) {
    workspace::kicker(ui, &car.kind(app).to_uppercase());
    workspace::title(
        ui,
        car.number,
        &format!(
            "{} · {} · {} {}",
            car.company(),
            car.maker,
            app.text("Epoche", "Era"),
            car.era
        ),
    );
    let height = if full {
        (ui.available_width() * 0.22).clamp(150., 285.)
    } else {
        131.
    };
    illustration::preview(ui, car, height);
    ui.horizontal_wrapped(|ui| {
        ui.label(car.status(app));
        if full {
            catalogue::favourite(ui, app, app.fleet.selected, car);
        }
    });
    let id = Id::unique("record-tabs");
    if !full {
        let tabs = [
            Item::tab(0, app.text("Modell", "Model")),
            Item::tab(1, app.text("Betrieb", "Operation")),
        ];
        if let Some(Event::Select(tab)) =
            Bar::new(id, car.number, &tabs).panel_tabs(ui, app.fleet.tab)
        {
            app.fleet.tab = tab;
        }
    }
    let data = facts(app, car);
    let vehicle = app.text("Fahrzeug", "Vehicle");
    let model = app.text("Modell", "Model");
    let operation = app.text("Einsatz", "Operation");
    let pairs: Vec<_> = data
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    let (main, more) = pairs.split_at(5);
    let (technical, location) = more.split_at(5);
    if full {
        let groups = [(vehicle, main), (model, technical), (operation, location)];
        if ui.available_width() >= 970. {
            ui.spacing_mut().item_spacing.x = 34.0;
            ui.columns(3, |columns| {
                for (column, (title, rows)) in columns.iter_mut().zip(groups) {
                    workspace::section(column, title, rows);
                }
            });
        } else {
            for (title, rows) in groups {
                workspace::section(ui, title, rows);
            }
        }
    } else {
        let (_, facts) = pairs.split_at(1);
        let (properties, running) = facts.split_at(6);
        for &(name, value) in if app.fleet.tab == 0 {
            properties
        } else {
            running
        } {
            ui.columns(2, |columns| {
                if let [key, output] = columns {
                    key.weak(name);
                    output.with_layout(egui::Layout::top_down(egui::Align::RIGHT), |ui| {
                        ui.strong(value);
                    });
                }
            });
        }
        if ui
            .add(Action::new(
                id.with("expand"),
                app.text("Datenblatt öffnen", "Open data sheet"),
            ))
            .clicked()
        {
            app.fleet.view = View::Sheet;
        }
    }
}

pub(super) fn facts(app: &Gallery, car: Vehicle) -> [(&'static str, String); 15] {
    let light = if car.dcc == 0 {
        "–"
    } else {
        app.text("Lichtwechsel", "Directional")
    };
    let sound = if car.sound {
        app.text("Ja", "Yes")
    } else {
        app.text("Nein", "No")
    };
    let inventory = crate::vehicle::FLEET
        .iter()
        .position(|v| v.number == car.number)
        .unwrap_or_default()
        + 1;
    [
        (
            app.text("Fahrzeugart", "Vehicle type"),
            car.kind(app).to_owned(),
        ),
        (app.text("Hersteller", "Manufacturer"), car.maker.to_owned()),
        (
            app.text("Bahnverwaltung", "Railway"),
            car.company().to_owned(),
        ),
        (app.text("Epoche", "Era"), car.era.to_owned()),
        (
            app.text("Lackierung", "Livery"),
            app.text(car.paint.0, car.paint.1).to_owned(),
        ),
        (app.text("Spurweite", "Gauge"), "H0 · 1:87".to_owned()),
        (
            app.text("Länge über Puffer", "Length over buffers"),
            format!("{} mm", car.length),
        ),
        (app.text("Digitaladresse", "Address"), car.digital()),
        ("Sound", sound.to_owned()),
        (app.text("Beleuchtung", "Lighting"), light.to_owned()),
        (
            app.text("Standort", "Location"),
            app.text(car.location.0, car.location.1).to_owned(),
        ),
        (app.text("Zug", "Service"), car.service.to_owned()),
        (app.text("Anlage", "Layout"), "Lindenau".to_owned()),
        ("Status", car.status(app).to_owned()),
        (
            app.text("Inventarnummer", "Stock number"),
            format!("H0 / {inventory:03}"),
        ),
    ]
}
