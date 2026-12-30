use std::collections::BTreeSet;

use egui::{Align, Frame, Id, Layout, RichText, ScrollArea, Ui, UiBuilder};
use flieder_egui::segmented::{self, Kind, Segment};
use flieder_egui::{Action, Field, status, workspace};

use crate::vehicle::{FLEET, Vehicle};
use crate::{Gallery, catalogue, filters, record};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) enum View {
    #[default]
    Images,
    Table,
    Sheet,
}

#[derive(Default, Clone, Copy, Eq, PartialEq)]
enum Sort {
    #[default]
    Original,
    Number,
    Maker,
    Kind,
}

pub(super) struct Fleet {
    pub(super) view: View,
    pub(super) selected: usize,
    pub(super) tab: usize,
    pub(super) favourites: BTreeSet<usize>,
    pub(super) compare: BTreeSet<usize>,
    pub(super) filter: filters::Filter,
    pub(super) dialog: Option<filters::Dialog>,
    query: String,
    saved_only: bool,
    order: Sort,
}

impl Default for Fleet {
    fn default() -> Self {
        Self {
            view: View::Images,
            selected: 0,
            tab: 0,
            favourites: BTreeSet::from([0, 3]),
            compare: BTreeSet::new(),
            filter: filters::Filter::default(),
            dialog: None,
            query: String::new(),
            saved_only: false,
            order: Sort::Original,
        }
    }
}

impl Fleet {
    pub(super) fn open(&mut self, vehicle: usize) {
        self.selected = vehicle;
        self.reset();
    }

    pub(super) fn reset(&mut self) {
        self.saved_only = false;
        self.query.clear();
        self.filter = filters::Filter::default();
    }

    fn matches(&self, index: usize, car: Vehicle, app: &Gallery) -> bool {
        if self.saved_only && !self.favourites.contains(&index) || !self.filter.matches(car) {
            return false;
        }
        if self.query.trim().is_empty() {
            return true;
        }
        let haystack = format!(
            "{} {} {} {} {} {} {} {}",
            car.number,
            car.company(),
            car.kind(app),
            car.maker,
            car.era,
            car.service,
            car.status(app),
            car.digital()
        )
        .to_lowercase();
        self.query
            .split_whitespace()
            .all(|term| term.eq_ignore_ascii_case("br") || haystack.contains(&term.to_lowercase()))
    }

    pub(super) fn rows(&self, app: &Gallery) -> Vec<(usize, Vehicle)> {
        let mut rows: Vec<_> = FLEET
            .into_iter()
            .enumerate()
            .filter(|(index, car)| self.matches(*index, *car, app))
            .collect();
        match self.order {
            Sort::Original => {}
            Sort::Number => rows.sort_by_key(|(_, car)| car.number),
            Sort::Maker => rows.sort_by_key(|(_, car)| car.maker),
            Sort::Kind => rows.sort_by_key(|(_, car)| car.kind(app)),
        }
        rows
    }

    pub(super) fn toggle_compare(&mut self, key: usize) {
        if !self.compare.remove(&key) && self.compare.len() < 3 {
            self.compare.insert(key);
        }
    }
}

pub(super) fn tools(ui: &mut Ui, app: &mut Gallery) {
    let id = Id::unique("catalogue-tools");
    let filter = if app.fleet.filter.is_empty() {
        String::from("Filter")
    } else {
        format!("Filter ({})", app.fleet.filter.count())
    };
    if ui.add(Action::new(id.with("filter"), &filter)).clicked() {
        app.fleet.dialog = Some(filters::Dialog::Filter);
    }
    let width = ui.max_rect().width().clamp(150., 306.);
    ui.allocate_ui_with_layout(
        egui::vec2(width, ui.spacing().interact_size.y),
        Layout::top_down(Align::Min),
        |ui| {
            let name = app.text("Suche", "Search");
            let input = Field::search(ui, id.with("query"), name, &mut app.fleet.query)
                .label_position(flieder_egui::LabelPosition::Column(0.2));
            ui.add(input);
        },
    );
    let favourites = app.text("Favoriten", "Favourites");
    if ui
        .add(Action::toggle(
            id.with("saved"),
            favourites,
            app.fleet.saved_only,
        ))
        .clicked()
    {
        app.fleet.saved_only = !app.fleet.saved_only;
    }
    let choices = [
        (Sort::Original, app.text("Reihenfolge", "Original order")),
        (Sort::Number, app.text("Betriebsnummer", "Number")),
        (Sort::Maker, app.text("Hersteller", "Manufacturer")),
        (Sort::Kind, app.text("Fahrzeugart", "Vehicle type")),
    ];
    let name = choices
        .iter()
        .find(|(kind, _)| *kind == app.fleet.order)
        .map_or("", |(_, name)| *name);
    let response = ui.add(Action::new(id.with("sort"), name));
    egui::Popup::menu(&response).show(|ui| {
        for (index, (order, label)) in choices.into_iter().enumerate() {
            if ui.add(Action::flat(id.with(index), label)).clicked() {
                app.fleet.order = order;
                ui.close();
            }
        }
    });
    let text = app.text("Vergleich", "Compare");
    let compare = if app.fleet.compare.is_empty() {
        text.to_owned()
    } else {
        format!("{text} ({})", app.fleet.compare.len())
    };
    if ui
        .add(Action::primary(
            id.with("compare"),
            &compare,
            &app.palette(),
        ))
        .clicked()
    {
        app.fleet.dialog = Some(filters::Dialog::Compare);
    }
}

pub(super) fn select_view(ui: &mut Ui, app: &mut Gallery) {
    let rows = app.fleet.rows(app);
    if !rows.iter().any(|(index, _)| *index == app.fleet.selected)
        && let Some(&(first, _)) = rows.first()
    {
        app.fleet.selected = first;
    }
    ui.horizontal_wrapped(|ui| {
        let options = [
            Segment::new(View::Images, app.text("Bilder", "Images")),
            Segment::new(View::Table, app.text("Tabelle", "Table")),
            Segment::new(View::Sheet, app.text("Datenblatt", "Data sheet")),
        ];
        let id = Id::unique("catalogue-view");
        if let Some(view) = segmented::show(
            ui,
            id,
            app.text("Ansicht", "View"),
            Kind::Text,
            app.fleet.view,
            &options,
        ) {
            app.fleet.view = view;
        }
        let noun = if rows.len() == 1 {
            app.text("Fahrzeug", "vehicle")
        } else {
            app.text("Fahrzeuge", "vehicles")
        };
        let count = format!("{} {noun}", rows.len());
        if ui.available_width() > 130. {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                status::show(ui, id.with("count"), &count);
            });
        } else {
            ui.label(count);
        }
    });
    ui.add_space(6.);
}

pub(super) fn show(ui: &mut Ui, app: &mut Gallery) -> bool {
    let rows = app.fleet.rows(app);
    if rows.is_empty() {
        workspace::title(
            ui,
            app.text("Keine Fahrzeuge gefunden", "No vehicles found"),
            app.text(
                "Ändere die Suche oder entferne Filter.",
                "Change the search or clear the filters.",
            ),
        );
        if ui
            .add(Action::new(
                Id::unique("reset-list"),
                app.text("Alle Fahrzeuge zeigen", "Show all vehicles"),
            ))
            .clicked()
        {
            app.fleet.reset();
        }
        return false;
    }
    let id = Id::unique(("inventory", app.fleet.view));
    if app.fleet.view == View::Images {
        ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink([false, false])
            .show(ui, |ui| catalogue::images(ui, app, &rows))
            .inner
    } else {
        let text = app.text("Bestand", "Inventory");
        workspace::panel(
            ui,
            id,
            |ui| {
                Frame::new().inner_margin(10).show(ui, |ui| {
                    ui.heading(format!("{text}  ·  {}", rows.len()));
                });
            },
            |ui| catalogue::table(ui, app, &rows),
        )
    }
}

pub(super) fn inspect(ui: &mut Ui, app: &mut Gallery) {
    if let Some(&car) = FLEET.get(app.fleet.selected)
        && app.fleet.matches(app.fleet.selected, car, app)
    {
        record::show(ui, app, car, false);
    } else {
        ui.label(RichText::new(app.text("Keine Auswahl", "No selection")).weak());
    }
}

pub(super) fn sheet(ui: &mut Ui, app: &mut Gallery) {
    let bounds = ui.available_rect_before_wrap();
    let rows = app.fleet.rows(app);
    if rows.is_empty() {
        show(ui, app);
        return;
    }
    let wide = bounds.width() > 940.;
    let mut list = bounds;
    let mut detail = bounds;
    if wide {
        list.set_width((bounds.width() * 0.22).max(325.));
        detail.min.x = list.right() + 20.;
    } else {
        list.set_height(103.);
        detail.min.y = list.bottom() + 10.;
    }
    let mut nav = ui.new_child(UiBuilder::new().max_rect(list));
    nav.shrink_clip_rect(list);
    catalogue::rail(&mut nav, app, &rows, wide);
    let mut page = ui.new_child(UiBuilder::new().max_rect(detail));
    page.shrink_clip_rect(detail);
    workspace::inspector(&mut page, Id::unique("record"), |ui| {
        if let Some(&car) = FLEET.get(app.fleet.selected) {
            record::show(ui, app, car, true);
        }
    });
    ui.advance_cursor_after_rect(bounds);
}
