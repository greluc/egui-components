//! A localised form with reversible, session-only state.

use egui::{Id, TextEdit, Ui};
use flieder_egui::design::{Message, Palette};
use flieder_egui::i18n::{Catalogue, Error};
use flieder_egui::{Action, Field, responsive, status};

struct Labels {
    name: String,
    error: String,
    preview: String,
    hint: String,
    applied: String,
    apply: String,
    reset: String,
}

impl Labels {
    fn load(locale: &str, source: &str) -> Result<Self, Error> {
        let copy = Catalogue::try_new(locale, [source])?;
        Ok(Self {
            name: copy.format("name", None)?.into_owned(),
            error: copy.format("empty-name", None)?.into_owned(),
            preview: copy.format("preview", None)?.into_owned(),
            hint: copy.format("hint", None)?.into_owned(),
            applied: copy.format("applied", None)?.into_owned(),
            apply: copy.label(Message::Apply).to_owned(),
            reset: copy.label(Message::Reset).to_owned(),
        })
    }
}

pub(super) struct Controls {
    english: Labels,
    german: Labels,
    use_german: bool,
    draft: String,
    applied: String,
}

impl Controls {
    pub(super) fn try_new() -> Result<Self, Error> {
        Ok(Self {
            english: Labels::load("en-GB", include_str!("en-GB.ftl"))?,
            german: Labels::load("de-DE", include_str!("de-DE.ftl"))?,
            use_german: false,
            draft: String::new(),
            applied: String::new(),
        })
    }

    pub(super) fn show(&mut self, ui: &mut Ui, palette: &Palette) {
        let id = Id::unique("byline");
        ui.horizontal_wrapped(|ui| {
            for (german, label) in [(false, "English (UK)"), (true, "Deutsch")] {
                let button = Action::toggle(id.with(german), label, self.use_german == german);
                if ui.add(button).clicked() {
                    self.use_german = german;
                }
            }
        });
        let labels = if self.use_german {
            &self.german
        } else {
            &self.english
        };
        responsive::panes(ui, 360.0, &[id, id.with("preview")], |ui, pane| {
            if pane == id {
                let invalid = !self.draft.is_empty() && self.draft.trim().is_empty();
                let error = invalid.then_some(labels.error.as_str());
                let edit = TextEdit::singleline(&mut self.draft).desired_width(f32::INFINITY);
                ui.add(Field::new(id.with("name"), &labels.name, edit).with_error(error));
                ui.horizontal_wrapped(|ui| {
                    let apply = Action::primary(id.with("apply"), &labels.apply, palette);
                    let value = self.draft.trim();
                    if ui
                        .add_enabled(!value.is_empty() && value != self.applied, apply)
                        .clicked()
                    {
                        value.clone_into(&mut self.applied);
                    }
                    if ui
                        .add(Action::new(id.with("reset"), &labels.reset))
                        .clicked()
                    {
                        self.draft.clear();
                        self.applied.clear();
                    }
                });
            } else {
                ui.heading(&labels.preview);
                let message = if self.applied.is_empty() {
                    &labels.hint
                } else {
                    ui.label(&self.applied);
                    &labels.applied
                };
                status::show(ui, id.with("status"), message);
            }
        });
    }
}
