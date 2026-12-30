use std::collections::{BTreeMap, BTreeSet};

use egui::{Id, Modal, ScrollArea, Ui};
use flieder_egui::Action;

use crate::vehicle::{FLEET, Shape, Vehicle};
use crate::{Gallery, illustration, record};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum Dialog {
    Filter,
    Compare,
}

#[derive(Default)]
pub(super) struct Filter(BTreeMap<Family, BTreeSet<&'static str>>);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum Family {
    Kind,
    Maker,
    Era,
    Status,
}

impl Family {
    const fn title(self, app: &Gallery) -> &'static str {
        match self {
            Self::Kind => app.text("Fahrzeugart", "Vehicle type"),
            Self::Maker => app.text("Hersteller", "Manufacturer"),
            Self::Era => app.text("Epoche", "Era"),
            Self::Status => app.text("Zustand", "Status"),
        }
    }

    fn key(self, car: Vehicle) -> &'static str {
        match self {
            Self::Kind => match car.shape {
                Shape::Coach | Shape::Tank | Shape::Goods => "Wagen",
                Shape::Railbus => "Triebwagen",
                Shape::Diesel | Shape::Express | Shape::Ocean | Shape::Electric | Shape::Red => {
                    "Lokomotiven"
                }
            },
            Self::Maker => car.maker,
            Self::Era => car.era,
            Self::Status => match car.location.0 {
                "Depot" => "Im Depot",
                "Werkstatt" => "Wartung",
                _ => "Im Einsatz",
            },
        }
    }

    fn title_for(key: &'static str, app: &Gallery) -> &'static str {
        if !app.english {
            return key;
        }
        match key {
            "Wagen" => "Carriages and wagons",
            "Triebwagen" => "Railcars",
            "Lokomotiven" => "Locomotives",
            "Im Depot" => "In depot",
            "Wartung" => "Servicing",
            "Im Einsatz" => "In service",
            _ => key,
        }
    }
}

impl Filter {
    pub(super) fn count(&self) -> usize {
        self.0.values().map(BTreeSet::len).sum()
    }
    pub(super) fn is_empty(&self) -> bool {
        self.count() == 0
    }
    pub(super) fn matches(&self, car: Vehicle) -> bool {
        self.0
            .iter()
            .all(|(family, keys)| keys.is_empty() || keys.contains(family.key(car)))
    }
}

pub(super) fn dialog(ui: &Ui, app: &mut Gallery) {
    let Some(which) = app.fleet.dialog else {
        return;
    };
    let id = Id::unique(("inventory-dialog", which));
    let viewport = ui.content_rect();
    let mut close = false;
    let modal = Modal::new(id).show(ui.ctx(), |ui| {
        ui.set_width((viewport.width() - 60.).clamp(150., 830.));
        ui.horizontal_wrapped(|ui| {
            ui.heading(match which {
                Dialog::Filter => "Filter",
                Dialog::Compare => app.text("Vergleich", "Compare"),
            });
            close = ui
                .add(Action::new(id.with("done"), app.text("Schließen", "Close")))
                .clicked();
            if which == Dialog::Filter
                && ui
                    .add(Action::flat(
                        id.with("clear"),
                        app.text("Zurücksetzen", "Reset"),
                    ))
                    .clicked()
            {
                app.fleet.reset();
            }
        });
        ScrollArea::vertical()
            .max_height((viewport.height() - 220.).max(80.))
            .show(ui, |ui| match which {
                Dialog::Filter => filter(ui, app, id),
                Dialog::Compare => compare(ui, app, id),
            });
    });
    if modal.should_close() || close {
        app.fleet.dialog = None;
    }
}

fn filter(ui: &mut Ui, app: &mut Gallery, id: Id) {
    for family in [Family::Kind, Family::Maker, Family::Era, Family::Status] {
        ui.heading(family.title(app));
        let keys: BTreeSet<_> = FLEET.into_iter().map(|car| family.key(car)).collect();
        ui.horizontal_wrapped(|ui| {
            for key in keys {
                let text = Family::title_for(key, app);
                let active = app.fleet.filter.0.entry(family).or_default();
                if ui
                    .add(Action::toggle(
                        id.with((family, key)),
                        text,
                        active.contains(key),
                    ))
                    .clicked()
                    && !active.remove(key)
                {
                    active.insert(key);
                }
            }
        });
    }
}

fn compare(ui: &mut Ui, app: &mut Gallery, id: Id) {
    ui.label(app.text(
        "Wähle zwei oder drei Fahrzeuge aus.",
        "Select two or three vehicles.",
    ));
    ui.horizontal_wrapped(|ui| {
        for (index, car) in FLEET.into_iter().enumerate() {
            let picked = app.fleet.compare.contains(&index);
            let action = Action::toggle(id.with(index), car.number, picked);
            if ui
                .add_enabled(picked || app.fleet.compare.len() < 3, action)
                .clicked()
            {
                app.fleet.toggle_compare(index);
            }
        }
    });
    if app.fleet.compare.len() < 2 {
        return;
    }
    let vehicles: Vec<_> = app
        .fleet
        .compare
        .iter()
        .filter_map(|&index| FLEET.get(index))
        .collect();
    let sets: Vec<_> = vehicles
        .iter()
        .map(|car| record::facts(app, **car))
        .collect();
    ui.columns(vehicles.len(), |columns| {
        for (column, car) in columns.iter_mut().zip(vehicles) {
            illustration::preview(column, *car, 79.);
            column.strong(car.number);
        }
    });
    if let Some(first) = sets.first() {
        for (index, (name, value)) in first.iter().enumerate() {
            ui.separator();
            let differs = sets
                .iter()
                .any(|facts| facts.get(index).is_some_and(|(_, v)| v != value));
            if differs {
                ui.strong(format!(
                    "{name}  ·  {}",
                    app.text("Unterschied", "Difference")
                ));
            } else {
                ui.weak(*name);
            }
            ui.columns(sets.len(), |columns| {
                for (column, facts) in columns.iter_mut().zip(&sets) {
                    if let Some((_, text)) = facts.get(index) {
                        column.label(text);
                    }
                }
            });
        }
    }
}
