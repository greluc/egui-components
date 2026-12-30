use egui::{Id, RichText, Sense, Ui};
use flieder_egui::inputs::Slider;
use flieder_egui::{Action, workspace};

use crate::{Gallery, cards, illustration, tasks, vehicle::FLEET};

pub(super) fn show(ui: &mut Ui, app: &mut Gallery) {
    match app.task {
        0 => track(ui, app),
        1 => service(ui, app),
        _ => throttle(ui, app),
    }
}

fn track(ui: &mut Ui, app: &Gallery) {
    let (purpose, length, entry, exit) = match app.track {
        0 => (
            app.text("Bahnsteiggleis", "Platform track"),
            1420u16,
            "W1",
            "W4",
        ),
        1 => (
            app.text("Durchfahrgleis", "Through track"),
            1560,
            "W1",
            "W4",
        ),
        _ => (app.text("Gütergleis", "Goods track"), 1130, "W2", "W3"),
    };
    workspace::kicker(ui, app.text("INSPEKTOR", "INSPECTOR"));
    workspace::title(ui, tasks::track(app), purpose);
    workspace::section(
        ui,
        app.text("Geometrie", "Geometry"),
        &[
            (
                app.text("Länge", "Length"),
                tasks::LENGTHS.get(app.track).copied().unwrap_or_default(),
            ),
            (app.text("Steigung", "Gradient"), app.text("0,0 %", "0.0 %")),
            (app.text("Winkel", "Angle"), "0°"),
        ],
    );
    workspace::section(
        ui,
        app.text("Position", "Location"),
        &[
            (app.text("Ebene", "Level"), "0"),
            (app.text("Höhe", "Height"), "0 mm"),
        ],
    );
    workspace::section(
        ui,
        app.text("Anschlüsse", "Connections"),
        &[
            (app.text("Einfahrt", "Entry"), entry),
            (app.text("Ausfahrt", "Exit"), exit),
        ],
    );
    let count = length / 303;
    let free = length % 303;
    workspace::section(
        ui,
        app.text("Nutzlänge", "Usable length"),
        &[(
            &format!("{count} × 303 mm"),
            &format!("{free} mm {}", app.text("frei", "free")),
        )],
    );
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.), Sense::hover());
    ui.painter()
        .rect_filled(rect, 3, workspace::colours(ui).plot);
    let span = rect.width() * 303.0 / f32::from(length);
    for n in 0..count {
        let mut car = rect.translate(egui::vec2(f32::from(n) * span, 0.));
        car.set_width(span);
        ui.painter()
            .rect_filled(car.shrink(2.), 2, workspace::colours(ui).marker);
    }
}

fn service(ui: &mut Ui, app: &Gallery) {
    let (vehicle, role, from, stop, track, dep, next, arrival, end) = match app.train {
        0 => (
            0,
            app.text("BR 212 · Nahverkehr", "BR 212 · Local"),
            "Nordheim",
            "Lindenau",
            "1",
            "08:11",
            "Westfeld",
            "08:16",
            "Südbach",
        ),
        1 => (
            3,
            app.text("BR 140 · Güterverkehr", "BR 140 · Freight"),
            "Südbach",
            "Westfeld",
            "2",
            "08:09",
            "Lindenau",
            "08:14",
            "Nordheim",
        ),
        _ => (
            2,
            app.text("BR 212 · Übergabe", "BR 212 · Transfer"),
            "Nordheim",
            "Nordheim",
            "3",
            "08:18",
            "Lindenau",
            "08:24",
            "Westfeld",
        ),
    };
    workspace::kicker(ui, app.text("ZUGDETAILS", "TRAIN DETAILS"));
    workspace::title(
        ui,
        tasks::TRAINS.get(app.train).copied().unwrap_or_default(),
        role,
    );
    if let Some(car) = FLEET.get(vehicle) {
        illustration::preview(ui, *car, 110.);
        ui.label(format!(
            "{}   ·   {}   ·   {}",
            car.number,
            car.company(),
            car.kind(app)
        ));
    }
    let here = if app.train == 2 {
        app.text("Startbahnhof", "Origin")
    } else {
        app.text("Aktueller Halt", "Current stop")
    };
    workspace::section(
        ui,
        here,
        &[
            (app.text("Bahnhof", "Station"), stop),
            (app.text("Gleis", "Track"), track),
            (app.text("Abfahrt", "Departs"), dep),
        ],
    );
    workspace::section(
        ui,
        app.text("Nächster Halt", "Next stop"),
        &[
            (app.text("Bahnhof", "Station"), next),
            (app.text("Ankunft", "Arrives"), arrival),
        ],
    );
    workspace::section(
        ui,
        app.text("Laufweg", "Route"),
        &[
            (app.text("Von", "From"), from),
            (app.text("Nach", "To"), end),
        ],
    );
}

fn throttle(ui: &mut Ui, app: &mut Gallery) {
    let (vehicle, series, direction) = if app.route == 0 {
        (0, "BR 212", "Westfeld")
    } else {
        (3, "BR 140", "Nordheim")
    };
    let Some(car) = FLEET.get(vehicle) else {
        return;
    };
    workspace::kicker(ui, app.text("FAHRZEUG", "VEHICLE"));
    workspace::title(ui, series, &format!("{} · {}", car.service, car.number));
    illustration::preview(ui, *car, 105.);
    let label = app.text("Geschwindigkeit", "Speed");
    workspace::section(ui, label, &[]);
    ui.label(RichText::new(format!("{:.0} km/h", app.speed)).heading());
    let id = Id::unique(("speed", vehicle));
    ui.add_enabled_ui(app.powered, |ui| {
        if let Some(value) = Slider::new(id, label, app.scale)
            .external_labels()
            .length(ui.available_width())
            .touch_thumb()
            .show(ui, app.speed, |n| format!("{n:.0} km/h"))
        {
            app.speed = value;
        }
    });
    let step = (app.speed * 1.26).round();
    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "{}   {step:.0} / 126",
            app.text("Fahrstufe", "Step")
        ));
        if ui
            .add(Action::new(id.with("stop"), app.text("Stopp", "Stop")))
            .clicked()
        {
            app.loco_stop();
        }
    });
    workspace::section(
        ui,
        app.text("Zugmeldung", "Train report"),
        &[
            (
                app.text("Standort", "Location"),
                app.text(car.location.0, car.location.1),
            ),
            (app.text("Richtung", "Direction"), direction),
        ],
    );
    workspace::section(
        ui,
        app.text("Verbindung", "Connection"),
        &[
            (
                app.text("Anlage", "Layout"),
                app.text("Virtuell", "Virtual"),
            ),
            (
                app.text("Hardware", "Hardware"),
                app.text("Getrennt", "Disconnected"),
            ),
        ],
    );
    if ui
        .add(Action::new(
            id.with("sheet"),
            app.text("Fahrzeugakte öffnen", "Open vehicle record"),
        ))
        .clicked()
    {
        app.fleet.open(vehicle);
        app.fleet.view = cards::View::Sheet;
        app.select(3);
    }
}
