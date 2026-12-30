use egui::{
    Align, Align2, Color32, Id, Layout, Painter, Rect, RichText, ScrollArea, TextStyle, Ui,
    UiBuilder,
};
use flieder_egui::{Action, appearance::colour, typography, workspace};

use crate::vehicle::Vehicle;
use crate::{Gallery, cards::View, illustration};

pub(super) fn images(ui: &mut Ui, app: &mut Gallery, rows: &[(usize, Vehicle)]) -> bool {
    let width = ui.available_width() - 4.;
    let font = TextStyle::Body.resolve(ui.style()).size;
    let (columns, divisor) = if width >= font * 65. {
        (3, 3.)
    } else if width >= font * 43. {
        (2, 2.)
    } else {
        (1, 1.)
    };
    let gap = 16.;
    let card_width = (width + gap) / divisor - gap;
    let mut open = false;
    ui.spacing_mut().item_spacing = egui::Vec2::splat(gap);
    for row in rows.chunks(columns) {
        ui.horizontal(|ui| {
            for &(id, car) in row {
                open |= image(ui, app, id, car, card_width);
            }
        });
    }
    open
}

fn describe(ui: &Ui, id: Id, app: &Gallery, car: Vehicle) {
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_description(format!(
            "{} · {} · {} · {} · {} mm · {}",
            car.kind(app),
            car.maker,
            car.era,
            car.status(app),
            car.length,
            car.digital()
        ));
    });
}

fn image(ui: &mut Ui, app: &mut Gallery, index: usize, car: Vehicle, width: f32) -> bool {
    let id = Id::unique(("vehicle", car.number));
    let font = typography::semibold(ui.style());
    let photo = (width * 0.29).clamp(96., 107.);
    let save_width = ui.spacing().interact_size.x + 8.;
    let height = font.size.mul_add(6.7, photo) + ui.spacing().interact_size.y + 10.;
    let selected = app.fleet.selected == index;
    let style = ui.style().clone();
    let response = workspace::card(
        ui,
        id,
        car.number,
        selected,
        egui::vec2(width, height),
        |p, area| {
            let mut picture = area;
            picture.set_height(photo);
            illustration::card(p, picture, car, save_width);
            let mut text = area.shrink(16.);
            text.min.y = picture.bottom() + 12.;
            metadata(&style, p, text, app, car);
        },
    );
    describe(ui, id, app, car);
    let mut open = response.clicked();
    if open {
        app.fleet.selected = index;
    }
    let mut buttons = response.rect.shrink2(egui::vec2(12., 6.));
    buttons.min.y = buttons.bottom() - ui.spacing().interact_size.y - 4.;
    let mut bar = ui.new_child(
        UiBuilder::new()
            .max_rect(buttons)
            .layout(Layout::left_to_right(Align::Center)),
    );
    compare(&mut bar, app, index, car);
    bar.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let name = format!("{} {}", app.text("Details zu", "Details for"), car.number);
        if ui
            .add(Action::link(id.with("details"), "Details").accessible_name(&name))
            .clicked()
        {
            app.fleet.selected = index;
            app.fleet.view = View::Sheet;
            open = true;
        }
    });
    let mut corner = response.rect.shrink(7.);
    corner.set_height(ui.spacing().interact_size.y);
    let mut save = ui.new_child(
        UiBuilder::new()
            .max_rect(corner)
            .layout(Layout::right_to_left(Align::Center)),
    );
    favourite(&mut save, app, index, car);
    open
}

pub(super) fn favourite(ui: &mut Ui, app: &mut Gallery, index: usize, car: Vehicle) {
    let saved = app.fleet.favourites.contains(&index);
    let name = format!("{} · {}", car.number, app.text("Favorit", "Favourite"));
    let action = Action::toggle(Id::unique(("favourite", index)), "", saved).accessible_name(&name);
    let response = ui.add(action).on_hover_text(name);
    let centre = response.rect.center();
    let star: Vec<_> = (0..10u8)
        .map(|point| {
            let angle =
                f32::from(point).mul_add(std::f32::consts::PI / 5., -std::f32::consts::FRAC_PI_2);
            centre + egui::Vec2::angled(angle) * if point % 2 == 0 { 10.0 } else { 5.0 }
        })
        .collect();
    let ink = if saved {
        ui.visuals().selection.stroke.color
    } else {
        ui.visuals().text_color()
    };
    ui.painter().add(egui::Shape::closed_line(
        star,
        egui::Stroke::new(if saved { 2.8 } else { 1.6 }, ink),
    ));
    if response.clicked() && !app.fleet.favourites.remove(&index) {
        app.fleet.favourites.insert(index);
    }
}

fn compare(ui: &mut Ui, app: &mut Gallery, index: usize, car: Vehicle) {
    let picked = app.fleet.compare.contains(&index);
    let text = if picked {
        app.text("Im Vergleich", "Comparing")
    } else {
        app.text("Vergleichen", "Compare")
    };
    let full = format!("{text} · {}", car.number);
    let action = Action::toggle(Id::unique(("pick", index)), text, picked).accessible_name(&full);
    if ui
        .add_enabled(picked || app.fleet.compare.len() < 3, action)
        .clicked()
    {
        app.fleet.toggle_compare(index);
    }
}

fn metadata(style: &egui::Style, p: &Painter, rect: Rect, app: &Gallery, car: Vehicle) {
    let mut typeface = typography::semibold(style);
    let mut small = TextStyle::Body.resolve(style);
    small.size *= 0.86;
    let base = typeface.size;
    let ink = style.visuals.text_color();
    let secondary = style.visuals.weak_text_color();
    let marker = colour(app.palette().workspace().marker);
    p.text(
        rect.left_top(),
        Align2::LEFT_TOP,
        car.maker.to_uppercase(),
        small.clone(),
        marker,
    );
    p.text(
        rect.right_top(),
        Align2::RIGHT_TOP,
        car.kind(app),
        small.clone(),
        secondary,
    );
    typeface.size *= 1.35;
    let y = base.mul_add(2.35, rect.top());
    p.text(
        egui::pos2(rect.left(), y),
        Align2::LEFT_CENTER,
        car.number,
        typeface,
        ink,
    );
    let status = p.text(
        egui::pos2(rect.right(), y),
        Align2::RIGHT_CENTER,
        car.status(app),
        small.clone(),
        ink,
    );
    p.circle_filled(status.left_center() - egui::vec2(9., 0.), 4., dot(app, car));
    let specs = format!(
        "{}    {} {}    {} mm    {}",
        car.company(),
        app.text("Epoche", "Era"),
        car.era,
        car.length,
        car.digital()
    );
    p.text(
        egui::pos2(rect.left(), base.mul_add(4.4, rect.top())),
        Align2::LEFT_CENTER,
        specs,
        small,
        secondary,
    );
    p.hline(
        rect.x_range(),
        base.mul_add(5.8, rect.top()),
        egui::Stroke::new(1., colour(app.palette().workspace().divider)),
    );
}

fn dot(app: &Gallery, car: Vehicle) -> Color32 {
    let p = app.palette();
    colour(match car.location.0 {
        "Depot" => p.secondary,
        "Werkstatt" => p.warning,
        _ => p.success,
    })
}

pub(super) fn table(ui: &mut Ui, app: &mut Gallery, rows: &[(usize, Vehicle)]) -> bool {
    let mut open = false;
    let wide = ui.available_width() > typography::semibold(ui.style()).size * 60.;
    if wide {
        let labels = if app.english {
            [
                "Image",
                "Number",
                "Vehicle type",
                "Maker",
                "Era",
                "DCC",
                "Location",
                "Status",
            ]
        } else {
            [
                "Bild",
                "Betriebsnr.",
                "Art",
                "Hersteller",
                "Epoche",
                "DCC",
                "Standort",
                "Status",
            ]
        };
        let width = ui.available_width() - 158.;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 34.), egui::Sense::hover());
        cells(ui.style(), ui.painter(), rect, &labels, true);
    }
    for &(index, car) in rows {
        ui.horizontal(|ui| {
            let width = if wide {
                ui.available_width() - 158.
            } else {
                ui.available_width()
            };
            open |= entry(ui, app, index, car, width, wide);
            if wide {
                compare(ui, app, index, car);
            }
        });
    }
    ui.label(
        RichText::new(app.text(
            "Zeile auswählen, um das Datenblatt zu öffnen.",
            "Select a row to inspect the vehicle.",
        ))
        .weak(),
    );
    open
}

fn cells(style: &egui::Style, p: &Painter, rect: Rect, values: &[&str], heading: bool) {
    let font = TextStyle::Body.resolve(style);
    let ink = if heading {
        style.visuals.weak_text_color()
    } else {
        style.visuals.text_color()
    };
    for (n, (x, value)) in [0.02, 0.154, 0.299, 0.449, 0.573, 0.667, 0.737, 0.876]
        .into_iter()
        .zip(values)
        .enumerate()
    {
        let face = if n == 1 && !heading {
            typography::semibold(style)
        } else {
            font.clone()
        };
        p.text(
            egui::pos2(rect.width().mul_add(x, rect.left()), rect.center().y),
            Align2::LEFT_CENTER,
            value,
            face,
            ink,
        );
    }
}

fn entry(
    ui: &mut Ui,
    app: &mut Gallery,
    index: usize,
    car: Vehicle,
    width: f32,
    wide: bool,
) -> bool {
    let id = Id::unique(("stock-row", index));
    let name = car.number;
    let font = typography::semibold(ui.style());
    let selected = app.fleet.selected == index;
    let style = ui.style().clone();
    let response = workspace::card(
        ui,
        id,
        name,
        selected,
        egui::vec2(width, (font.size * 4.2).max(63.)),
        |p, area| {
            let mut image = area.shrink(7.);
            image.set_width(if wide {
                area.width() * 0.126
            } else {
                area.width() * 0.34
            });
            illustration::draw(p, image, car);
            if wide {
                let address = if car.dcc == 0 {
                    String::from("–")
                } else {
                    car.dcc.to_string()
                };
                cells(
                    &style,
                    p,
                    area,
                    &[
                        "",
                        name,
                        car.kind(app),
                        car.maker,
                        car.era,
                        &address,
                        app.text(car.location.0, car.location.1),
                        car.status(app),
                    ],
                    false,
                );
            } else {
                let left = image.right_center() + egui::vec2(12., 0.);
                p.text(
                    left,
                    Align2::LEFT_BOTTOM,
                    name,
                    font,
                    style.visuals.text_color(),
                );
                let sub = format!("{} · {}", car.kind(app), car.maker);
                p.text(
                    left,
                    Align2::LEFT_TOP,
                    sub,
                    TextStyle::Small.resolve(&style),
                    style.visuals.weak_text_color(),
                );
            }
        },
    );
    describe(ui, id, app, car);
    if response.clicked() {
        app.fleet.selected = index;
        true
    } else {
        false
    }
}

pub(super) fn rail(ui: &mut Ui, app: &mut Gallery, rows: &[(usize, Vehicle)], wide: bool) {
    if wide {
        ui.heading(format!(
            "{} · {}",
            app.text("Fahrzeuge", "Vehicles"),
            rows.len()
        ));
        ScrollArea::vertical().id_salt("records").show(ui, |ui| {
            for &(index, car) in rows {
                entry(ui, app, index, car, ui.available_width(), false);
            }
        });
    } else {
        ScrollArea::horizontal().id_salt("records").show(ui, |ui| {
            ui.horizontal(|ui| {
                for &(index, car) in rows {
                    entry(ui, app, index, car, 320., false);
                }
            });
        });
    }
}
