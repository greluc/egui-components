use egui::{Align, Frame, Id, Layout, Margin, RichText, Sense, Shape, Stroke, Ui};
use egui_extras::{Column, TableBuilder};
use flieder_egui::{appearance::colour, progress, typography, workspace};

use crate::{Gallery, tasks};

struct Part {
    number: &'static str,
    name: (&'static str, &'static str),
    stock: u8,
    required: u8,
}

const PARTS: [Part; 7] = [
    Part {
        number: "55201",
        name: ("Gerade G1", "Straight G1"),
        stock: 24,
        required: 24,
    },
    Part {
        number: "55212",
        name: ("Bogen R2", "Curve R2"),
        stock: 8,
        required: 12,
    },
    Part {
        number: "55220",
        name: ("Weiche links", "Left points"),
        stock: 3,
        required: 3,
    },
    Part {
        number: "55221",
        name: ("Weiche rechts", "Right points"),
        stock: 2,
        required: 2,
    },
    Part {
        number: "55209",
        name: ("Flexgleis", "Flexible track"),
        stock: 4,
        required: 6,
    },
    Part {
        number: "55280",
        name: ("Prellbock", "Buffer stop"),
        stock: 2,
        required: 2,
    },
    Part {
        number: "55271",
        name: ("Weichenantrieb", "Point motor"),
        stock: 5,
        required: 5,
    },
];

fn thumbnail(ui: &mut Ui, part: &Part) {
    let (area, _) = ui.allocate_exact_size(egui::vec2(102., 41.), Sense::hover());
    let p = ui.painter();
    let layers = workspace::colours(ui);
    p.rect_filled(area, 3, layers.plot);
    let at = |x, y| area.center() + egui::vec2(x, y);
    let ink = ui.visuals().weak_text_color();
    let rail = Stroke::new(1.7, ink);
    let path = |x: f32| match part.number {
        "55212" => x * x / 180. - 4.,
        "55209" => (x / 15.).sin() * 4.,
        _ => 0.,
    };
    if part.number == "55271" {
        p.rect_filled(
            egui::Rect::from_center_size(area.center(), egui::vec2(50., 16.)),
            3,
            ink,
        );
        p.line_segment([at(-40., 0.), at(40., 0.)], Stroke::new(3., layers.frame));
        return;
    }
    for i in -6i8..=6 {
        let x = f32::from(i) * 7.;
        p.line_segment(
            [at(x, path(x) - 8.), at(x, path(x) + 8.)],
            Stroke::new(3., layers.frame),
        );
    }
    for y in [-4., 4.] {
        let line: Vec<_> = (-45i8..=45)
            .map(|i| {
                let x = f32::from(i);
                at(x, path(x) + y)
            })
            .collect();
        p.add(Shape::line(line, rail));
        if matches!(part.number, "55220" | "55221") {
            let turn = if part.number == "55220" { -14. } else { 14. };
            p.add(Shape::line(
                vec![at(-14., y), at(18., turn + y), at(45., turn + y)],
                rail,
            ));
        }
    }
    if part.number == "55280" {
        p.line_segment(
            [at(15., -12.), at(15., 12.)],
            Stroke::new(5., layers.marker),
        );
    }
}

fn meter(ui: &mut Ui, app: &Gallery, have: u8, need: u8) {
    let ratio = f32::from(have) / f32::from(need);
    let label = format!("{:.0} %", ratio * 100.);
    let width = (ui.available_width() - 73.).max(40.);
    let (mut rect, _) = ui.allocate_exact_size(egui::vec2(width, 8.), Sense::hover());
    ui.painter()
        .rect_filled(rect, 4, workspace::colours(ui).plot);
    rect.set_width(rect.width() * ratio);
    let palette = app.palette();
    let hue = if have < need {
        palette.warning
    } else {
        palette.success
    };
    ui.painter().rect_filled(rect, 4, colour(hue));
    ui.label(label);
}

fn table(ui: &mut Ui, app: &Gallery, parts: &[&Part]) {
    let headings = if app.english {
        [
            "Part",
            "Article no.",
            "In stock",
            "Required",
            "Missing",
            "Coverage",
        ]
    } else {
        [
            "Bauteil",
            "Artikelnr.",
            "Bestand",
            "Bedarf",
            "Fehlt",
            "Deckung",
        ]
    };
    let (stock, required) = parts
        .iter()
        .fold((0, 0), |(s, r), p| (s + p.stock, r + p.required));
    let font = typography::semibold(ui.style());
    if ui.available_width() < font.size * 48.0 {
        for part in parts {
            ui.horizontal_wrapped(|ui| {
                thumbnail(ui, part);
                ui.label(RichText::new(app.text(part.name.0, part.name.1)).font(font.clone()));
                ui.label(part.number);
            });
            ui.label(format!(
                "{} / {}  ·  {} {}",
                part.stock,
                part.required,
                part.required - part.stock,
                app.text("fehlen", "missing")
            ));
            ui.horizontal(|ui| meter(ui, app, part.stock, part.required));
            ui.separator();
        }
        ui.horizontal(|ui| meter(ui, app, stock, required));
        return;
    }
    let width = ui.available_width();
    TableBuilder::new(ui)
        .id_salt("inventory")
        .cell_layout(Layout::left_to_right(Align::Center))
        .striped(false)
        .vscroll(false)
        .column(Column::exact(width * 0.32))
        .column(Column::exact(width * 0.13))
        .columns(Column::exact(width * 0.10), 3)
        .column(Column::remainder())
        .header(44., |mut row| {
            for name in headings {
                row.col(|ui| {
                    ui.label(RichText::new(name).weak());
                });
            }
        })
        .body(|mut body| {
            for part in parts {
                body.row(61., |mut row| {
                    row.col(|ui| {
                        if width >= font.size * 54.0 {
                            thumbnail(ui, part);
                        }
                        ui.label(
                            RichText::new(app.text(part.name.0, part.name.1)).font(font.clone()),
                        );
                    });
                    row.col(|ui| {
                        ui.label(part.number);
                    });
                    counts(&mut row, app, part.stock, part.required);
                });
            }
            body.row(56., |mut row| {
                row.col(|ui| {
                    ui.label(RichText::new(app.text("Summe", "Total")).font(font));
                });
                row.col(|_| {});
                counts(&mut row, app, stock, required);
            });
        });
}

fn counts(row: &mut egui_extras::TableRow<'_, '_>, app: &Gallery, stock: u8, required: u8) {
    for value in [stock, required, required - stock] {
        row.col(|ui| {
            ui.label(value.to_string());
        });
    }
    row.col(|ui| meter(ui, app, stock, required));
}

pub(super) fn show(ui: &mut Ui, app: &Gallery) {
    let parts: Vec<_> = PARTS
        .iter()
        .filter(|p| app.parts_filter == 0 || p.stock < p.required)
        .collect();
    workspace::panel(
        ui,
        Id::unique("construction"),
        |ui| {
            tasks::heading(ui, app);
        },
        |ui| {
            Frame::new()
                .inner_margin(Margin::symmetric(20, 0))
                .show(ui, |ui| {
                    table(ui, app, &parts);
                    ui.separator();
                    ui.label(
                        RichText::new(app.text(
                            "Gesamter Bauabschnitt · Bestand je Gruppe",
                            "Whole phase · Stock by category",
                        ))
                        .font(typography::semibold(ui.style())),
                    );
                    let groups = [
                        (app.text("Gleise", "Track"), 36, 42),
                        (app.text("Weichen", "Points"), 5, 5),
                        (app.text("Zubehör", "Accessories"), 7, 7),
                    ];
                    let display = |ui: &mut Ui, (name, stock, need): (&str, u8, u8)| {
                        ui.label(format!("{name}    {stock} / {need}"));
                        ui.horizontal(|ui| meter(ui, app, stock, need));
                    };
                    if ui.available_width() >= 680. {
                        ui.columns(3, |columns| {
                            for (ui, group) in columns.iter_mut().zip(groups) {
                                display(ui, group);
                            }
                        });
                    } else {
                        for group in groups {
                            display(ui, group);
                        }
                    }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        ui.label(if app.parts_filter == 0 {
                            app.text("7 Positionen", "7 items")
                        } else {
                            app.text("2 von 7 Positionen", "2 of 7 items")
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(app.text("6 Teile fehlen", "6 parts missing"));
                        });
                    });
                });
        },
    );
}

pub(super) fn inspect(ui: &mut Ui, app: &Gallery) {
    workspace::kicker(ui, app.text("BAUFORTSCHRITT", "BUILD PROGRESS"));
    workspace::title(ui, app.text("Gleisbau", "Track laying"), "");
    progress::show(
        ui,
        8.0 / 12.0,
        app.text("8 von 12 Aufgaben erledigt", "8 of 12 tasks complete"),
    );
    workspace::section(
        ui,
        app.text("Material", "Materials"),
        &[
            (
                app.text("Bedarf", "Required"),
                app.text("54 Teile", "54 parts"),
            ),
            (
                app.text("Vorhanden", "Available"),
                app.text("48 Teile", "48 parts"),
            ),
            (
                app.text("Fehlen", "Missing"),
                app.text("6 Teile", "6 parts"),
            ),
        ],
    );
    workspace::section(
        ui,
        app.text("Einkauf", "Shopping list"),
        &[
            (
                app.text("Bogen R2", "Curve R2"),
                app.text("4 Stück", "4 units"),
            ),
            (
                app.text("Flexgleis", "Flexible track"),
                app.text("2 Stück", "2 units"),
            ),
        ],
    );
    workspace::section(
        ui,
        app.text("Nächste Aufgabe", "Next task"),
        &[(
            app.text("Weiche W4", "Points W4"),
            app.text("Einpassen", "Fit"),
        )],
    );
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 90.), Sense::hover());
    let point = |x, y| rect.min + egui::vec2(x * rect.width() / 340., y);
    let layers = workspace::colours(ui);
    ui.painter().rect_filled(rect, 4, layers.plot);
    for line in [
        [(8., 40.), (45., 40.), (295., 40.), (332., 40.)],
        [(45., 40.), (72., 13.), (268., 13.), (295., 40.)],
        [(78., 40.), (105., 67.), (235., 67.), (262., 40.)],
        [(244., 13.), (268., 13.), (295., 40.), (320., 40.)],
    ] {
        let hue = if line[0].0 > 200. {
            layers.marker
        } else {
            layers.frame
        };
        ui.painter().add(Shape::line(
            line.into_iter().map(|(x, y)| point(x, y)).collect(),
            Stroke::new(3., hue),
        ));
    }
    ui.painter().circle(
        point(295., 40.),
        6.,
        layers.plot,
        Stroke::new(3., layers.marker),
    );
    ui.painter().text(
        point(295., 66.),
        egui::Align2::CENTER_CENTER,
        "W4",
        typography::semibold(ui.style()),
        ui.visuals().text_color(),
    );
}
