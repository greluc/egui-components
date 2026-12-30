use egui::{Align, Id, Layout, RichText, Ui};
use flieder_egui::design::{Capabilities, ControlRole};
use flieder_egui::icons::Icon;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::{ControlLayout, Density, typography};

use crate::Gallery;

pub(super) struct Navigation {
    task: usize,
    english: bool,
    touch: bool,
    hybrid: bool,
}

impl Navigation {
    pub(super) fn new(app: &Gallery) -> Self {
        Self {
            task: app.task,
            english: app.english,
            touch: app.size.density() == Density::Touch,
            hybrid: app.size.devices == Capabilities::Hybrid,
        }
    }

    pub(super) fn show(&self, ui: &mut Ui, context: Option<&str>) -> Option<Event<usize>> {
        let items = self.tabs();
        let name = if self.english {
            "Workspaces"
        } else {
            "Arbeitsbereiche"
        };
        let title = if self.english { "View" } else { "Ansicht" };
        let tabs = Bar::new(Id::unique("tasks"), name, &items);
        ui.horizontal(|ui| {
            let room = tabs.tabs_width(ui, self.task);
            let reserved = reserve(ui, context, title, room);
            let size = egui::vec2(
                (ui.available_width() - reserved).max(ui.spacing().interact_size.x),
                ui.spacing().interact_size.y,
            );
            let task = ui
                .allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_width(size.x);
                    tabs.tabs(ui, self.task)
                })
                .inner;
            let event = self.menu(ui, title);
            if let Some(context) = context {
                ui.separator();
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new("Lindenau").font(typography::semibold(ui.style())));
                    ui.label(RichText::new(context).weak());
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label("Simulation");
                });
            }
            event.or(task)
        })
        .inner
    }

    fn tabs(&self) -> [Item<'static, usize>; 5] {
        [
            (0, "Planen", "Plan", Icon::Measure),
            (1, "Simulieren", "Simulate", Icon::Record),
            (2, "Bauen", "Build", Icon::Layers),
            (3, "Verwalten", "Manage", Icon::Grid),
            (4, "Betreiben", "Operate", Icon::Settings),
        ]
        .map(|(key, de, en, icon)| Item::tab(key, if self.english { en } else { de }).icon(icon))
    }

    fn menu(&self, ui: &mut Ui, title: &str) -> Option<Event<usize>> {
        let [language, mode, touch, reset, about] = if self.english {
            [
                "Switch language",
                "Change colour mode",
                "Touch controls",
                "Reset example",
                "About this gallery",
            ]
        } else {
            [
                "Sprache wechseln",
                "Farbmodus wechseln",
                "Touch-Bedienung",
                "Beispiel zurücksetzen",
                "Über die Galerie",
            ]
        };
        let toggle = Item::check(17, touch, self.touch);
        let entries = [
            Item::command(10, language),
            Item::command(11, mode),
            if self.hybrid {
                toggle
            } else {
                toggle.disabled()
            },
            Item::command(12, reset),
            Item::command(16, about),
        ];
        Bar::new(
            Id::unique("main"),
            title,
            &[Item::submenu(0, title, &entries)],
        )
        .menu_bar(ui)
    }
}

fn reserve(ui: &mut Ui, context: Option<&str>, menu: &str, tabs: f32) -> f32 {
    let measure = |label: &str, font: egui::FontId| {
        ui.painter()
            .layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER)
            .size()
            .x
            .ceil()
    };
    let layout = ControlLayout::new(ui, ControlRole::Toolbar);
    let menu_width = layout
        .padding
        .x
        .mul_add(2.0, measure(menu, layout.font))
        .max(layout.minimum.x);
    let body = egui::TextStyle::Body.resolve(ui.style());
    let brand = measure("Flieder", egui::TextStyle::Heading.resolve(ui.style()));
    let summary = context.map_or(0.0, |text| {
        let project =
            measure("Lindenau", typography::semibold(ui.style())).max(measure(text, body.clone()));
        let separator = 10.0;
        separator + project + measure("Simulation", body)
    });
    let spaces = if context.is_some() { 5.0 } else { 2.0 };
    let slack = ui.available_width() - menu_width - summary - tabs - brand - 2.0;
    let normal = ui.spacing().item_spacing.x;
    let gap = (slack / spaces).clamp(normal.min(4.0), normal);
    let margin = gap.mul_add(-spaces, slack);
    if margin >= 0.0 {
        ui.spacing_mut().item_spacing.x = gap;
        let inset = if context.is_some() { 40.0 } else { 8.0 };
        let before = (margin * 0.6).min(inset);
        ui.add_space(before);
        ui.heading("Flieder");
        ui.add_space((margin - before).min(24.0));
    }
    let gaps = spaces - 1.0;
    ui.spacing()
        .item_spacing
        .x
        .mul_add(gaps, menu_width + summary)
}
