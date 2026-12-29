//! A small consumer using only public Flieder and egui APIs.

use egui::{Grid, Id, ScrollArea, Style, Ui};
use flieder_egui::design::{ControlRole, DensityPreference, Mode, Palette};
use flieder_egui::segmented::{self, Kind, Segment};
use flieder_egui::{Action, ControlLayout, Field, Motion, appearance};

use crate::document::{self, DOCUMENTS, Document, Status};
use crate::sizing;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
enum Order {
    #[default]
    Title,
    Priority,
}

#[derive(Default)]
pub(super) struct Queue {
    pub(super) saved: DensityPreference,
    query: String,
    status: Option<Status>,
    minimum: u8,
    order: Order,
    open: Option<&'static str>,
}

impl Queue {
    pub(super) fn apply(&self, style: &mut Style) {
        let _palette = appearance::brand(
            style,
            Mode::Dark,
            sizing::resolve(self.saved),
            Motion::Reduced,
        );
    }

    pub(super) fn show(&mut self, ui: &mut Ui) {
        ui.heading("Review queue");
        ui.label("Control size on a hybrid display");
        sizing::choose(ui, &mut self.saved);
        ui.separator();
        let mut copy = false;
        ui.horizontal_wrapped(|ui| {
            ui.add(Field::search(
                ui,
                Id::unique("search"),
                "Search",
                &mut self.query,
            ));
            copy = ui
                .add(Action::primary(
                    Id::unique("export"),
                    "Copy CSV",
                    &Palette::brand(Mode::Dark),
                ))
                .clicked();
        });
        self.filter(ui);
        self.sort(ui);
        ui.separator();
        let rows = self.visible();
        if copy {
            ui.ctx().copy_text(document::export(&rows));
        }
        if rows.is_empty() {
            ui.label("No documents match these filters.");
        } else {
            self.table(ui, &rows);
        }
    }

    fn filter(&mut self, ui: &mut Ui) {
        let options = [
            None,
            Some(Status::Ready),
            Some(Status::Draft),
            Some(Status::Archived),
        ];
        let counts = options.map(|status| {
            DOCUMENTS
                .iter()
                .filter(|item| status.is_none_or(|value| item.status == value))
                .count()
                .to_string()
        });
        let segments = options
            .into_iter()
            .zip(&counts)
            .map(|(key, count)| {
                Segment::new(key, key.map_or("All", Status::label)).with_count(count)
            })
            .collect::<Vec<_>>();
        if let Some(selected) = segmented::show(
            ui,
            Id::unique("filter"),
            "Document status",
            Kind::Text,
            self.status,
            &segments,
        ) {
            self.status = selected;
        }
    }

    fn sort(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label("Minimum priority");
            if let Some(chosen) = segmented::show(
                ui,
                Id::unique("priority"),
                "Minimum priority",
                Kind::Numbers,
                self.minimum,
                &[
                    Segment::new(0, "0"),
                    Segment::new(1, "1"),
                    Segment::new(2, "2"),
                    Segment::new(3, "3"),
                ],
            ) {
                self.minimum = chosen;
            }
            ui.label("Sort by");
            if let Some(chosen) = segmented::show(
                ui,
                Id::unique("sort"),
                "Sort by",
                Kind::Text,
                self.order,
                &[
                    Segment::new(Order::Title, "Title"),
                    Segment::new(Order::Priority, "Priority"),
                ],
            ) {
                self.order = chosen;
            }
        });
    }

    fn visible(&self) -> Vec<&'static Document> {
        let query = self.query.to_lowercase();
        let mut rows = DOCUMENTS
            .iter()
            .filter(|item| {
                item.priority >= self.minimum
                    && self.status.is_none_or(|value| value == item.status)
                    && item.title.to_lowercase().contains(&query)
            })
            .collect::<Vec<_>>();
        match self.order {
            Order::Title => rows.sort_by_key(|item| item.title),
            Order::Priority => rows.sort_by_key(|item| item.priority),
        }
        rows
    }

    fn table(&mut self, ui: &mut Ui, rows: &[&Document]) {
        let height = ControlLayout::new(ui, ControlRole::TableRow).minimum.y;
        let gap = ui.spacing().item_spacing.x;
        let width = ((ui.available_width() + gap) / 4.0 - gap).max(0.0);
        ScrollArea::horizontal().show(ui, |ui| {
            Grid::new("documents")
                .striped(true)
                .min_col_width(width)
                .min_row_height(height)
                .show(ui, |ui| {
                    for heading in ["Document", "Status", "Priority", "Details"] {
                        ui.strong(heading);
                    }
                    ui.end_row();
                    for item in rows {
                        ui.label(item.title);
                        ui.label(item.status.label());
                        ui.label(item.priority.to_string());
                        let active = self.open == Some(item.key);
                        let verb = if active { "Close" } else { "Open" };
                        let label = format!("{verb} {}", item.key);
                        let id = Id::unique("details").with(item.key);
                        if ui.add(Action::toolbar(id, &label)).clicked() {
                            self.open = (!active).then_some(item.key);
                        }
                        ui.end_row();
                    }
                });
        });
        if let Some(item) = rows.iter().find(|row| self.open == Some(row.key)) {
            ui.label(item.note);
        }
    }
}
