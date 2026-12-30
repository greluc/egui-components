//! Personal accents and an in-session report preview.

use egui::{Id, Ui};
use flieder_egui::design::{DensityPreference, Message, Mode, Palette, Rgb, Theme};
use flieder_egui::i18n::Catalogue;
use flieder_egui::theme_editor::{self, Draft, Edit};
use flieder_egui::{Action, Motion, ViewTheme, dialog, theme_picker};

use crate::{report, sizing};

pub(super) struct ThemeSettings {
    density: DensityPreference,
    draft: Draft,
    custom: Option<Rgb>,
    applied: Theme,
    palette: Palette,
    preview_open: bool,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            density: DensityPreference::Automatic,
            draft: Draft::default(),
            custom: None,
            applied: Theme::Violet,
            palette: Palette::default(),
            preview_open: false,
        }
    }
}

impl ThemeSettings {
    pub(super) fn select(&mut self, choice: Theme) {
        if self.draft.preview() != choice {
            self.draft = Draft::new(choice);
        }
    }

    pub(super) fn header(&self) -> (Rgb, Rgb) {
        if self.applied == Theme::Violet {
            (Rgb::AUBERGINE, Rgb::WHITE)
        } else {
            (self.palette.accent_fill, self.palette.on_accent)
        }
    }

    pub(super) fn resolve(&mut self, mode: Mode) -> ViewTheme {
        let theme = self.draft.preview();
        let density = sizing::resolve(self.density);
        if self.applied != theme || self.palette.mode != mode {
            self.palette = theme.profile(density).palette(mode);
            self.applied = theme;
        }
        ViewTheme::new(self.palette, density, Motion::Reduced)
    }

    pub(super) fn show(&mut self, ui: &mut Ui, labels: &Catalogue) {
        let id = Id::unique("theme");
        let label = |message| labels.label(message);
        ui.heading(label(Message::Theme));
        let initial = self.draft.preview();
        let mut selected = initial;
        theme_picker::show(ui, id.with("preset"), &mut selected, self.custom, label);
        self.select(selected);
        ui.label("Choose a preset or enter #RRGGBB to preview a personal accent.");
        let edit = theme_editor::show(
            ui,
            id.with("editor"),
            &mut self.draft,
            Theme::default(),
            "Enter a colour in the form #RRGGBB.",
            label,
        );
        if edit == Some(Edit::Apply)
            && let Theme::Custom(seed) = self.draft.saved()
        {
            self.custom = Some(seed);
        }
        if self.draft.preview() != initial {
            ui.ctx().request_repaint();
        }
        let opener = ui.add(Action::primary(
            id.with("preview"),
            "Preview report",
            &self.palette,
        ));
        self.preview_open = dialog::preview(
            ui,
            &opener,
            self.preview_open || opener.clicked(),
            "Weekly activity",
            label(Message::Close),
            report::values,
        );
        ui.heading("Control size");
        ui.label("This example models a screen with both touch and a precise pointer.");
        sizing::choose(ui, &mut self.density);
    }
}
