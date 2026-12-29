//! Alternative ways to navigate the same report.

use egui::{Id, ScrollArea, Ui, WidgetText};
use egui_dock::DockState;
use egui_tiles::{Tile, Tree};
use flieder_egui::Action;
use flieder_egui_integrations::{dock, tiles};

use crate::report;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum View {
    Overview,
    Archive,
    Dock,
    Tiles,
    Guide,
    Controls,
    Theme,
}

impl View {
    pub(super) fn choose(&mut self, ui: &mut Ui) {
        let active = *self;
        ui.horizontal_wrapped(|ui| {
            for (view, title) in [
                (Self::Overview, "Overview"),
                (Self::Archive, "All weeks"),
                (Self::Dock, "Dock"),
                (Self::Tiles, "Tiles"),
                (Self::Guide, "Counting rules"),
                (Self::Controls, "Controls"),
                (Self::Theme, "Theme"),
            ] {
                let button = Action::toggle(Id::unique(("view", view)), title, active == view);
                if ui.add(button).clicked() {
                    *self = view;
                }
            }
        });
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Pane {
    Trend,
    Values,
}

impl Pane {
    const ALL: [Self; 2] = [Self::Trend, Self::Values];

    const fn title(self) -> &'static str {
        match self {
            Self::Trend => "Trend",
            Self::Values => "Values",
        }
    }

    fn choose(ui: &mut Ui, view: View) -> Option<Self> {
        let mut selected = None;
        ui.horizontal_wrapped(|ui| {
            for (pane, action) in [(Self::Trend, "Show trend"), (Self::Values, "Show values")] {
                if ui
                    .add(Action::new(Id::unique((view, pane)), action))
                    .clicked()
                {
                    selected = Some(pane);
                }
            }
        });
        selected
    }

    fn show(self, ui: &mut Ui) {
        match self {
            Self::Trend => report::chart(ui),
            Self::Values => report::values(ui),
        }
    }
}

pub(super) struct Workspace {
    dock: DockState<Pane>,
    tiles: Tree<Pane>,
}

impl Workspace {
    pub(super) fn new() -> Self {
        Self {
            dock: DockState::new(Pane::ALL.to_vec()),
            tiles: Tree::new_tabs(Id::unique("tiles"), Pane::ALL.to_vec()),
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, view: View) -> Result<(), String> {
        match view {
            View::Overview => {
                ScrollArea::vertical()
                    .id_salt("overview")
                    .show(ui, report::overview);
            }
            View::Archive => report::archive(ui),
            View::Dock => dock::show_fixed(
                ui,
                Id::unique("report-dock"),
                "Report panels",
                &mut self.dock,
                ui.spacing().interact_size.x * 8.0,
                Pane::title,
                |ui, pane| pane.show(ui),
            )
            .map_err(|error| error.to_string())?,
            View::Tiles => {
                if let Some(pane) = Pane::choose(ui, view) {
                    self.tiles
                        .make_active(|_, tile| matches!(tile, Tile::Pane(item) if *item == pane));
                }
                let mut arrangement = tiles::behaviour(
                    |pane: &Pane| WidgetText::from(pane.title()),
                    |ui, _, pane| pane.show(ui),
                );
                self.tiles.ui(&mut arrangement, ui);
            }
            View::Guide | View::Controls | View::Theme => {}
        }
        Ok(())
    }
}
