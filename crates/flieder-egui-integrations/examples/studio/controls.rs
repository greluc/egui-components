//! A localised form with reversible, session-only state.

use std::error::Error;

use egui::{Id, RichText, TextEdit, Ui};
use flieder_egui::design::{Message, Palette};
use flieder_egui::i18n::{self, Catalogue};
use flieder_egui::inputs::{Change, Position, PositionPreview, Scale, Slider};
use flieder_egui::{Action, Field, responsive, status};

struct Labels {
    name: String,
    error: String,
    preview: String,
    hint: String,
    applied: String,
    marker: String,
    text_size: String,
    position_help: String,
    horizontal: String,
    vertical: String,
    apply: String,
    reset: String,
}

impl Labels {
    fn load(locale: &str, source: &str) -> Result<Self, i18n::Error> {
        let copy = Catalogue::try_new(locale, [source])?;
        Ok(Self {
            name: copy.format("name", None)?.into_owned(),
            error: copy.format("empty-name", None)?.into_owned(),
            preview: copy.format("preview", None)?.into_owned(),
            hint: copy.format("hint", None)?.into_owned(),
            applied: copy.format("applied", None)?.into_owned(),
            marker: copy.format("sample-name", None)?.into_owned(),
            text_size: copy.format("text-size", None)?.into_owned(),
            position_help: copy.format("position-help", None)?.into_owned(),
            horizontal: copy.format("horizontal-position", None)?.into_owned(),
            vertical: copy.format("vertical-position", None)?.into_owned(),
            apply: copy.label(Message::Apply).to_owned(),
            reset: copy.label(Message::Reset).to_owned(),
        })
    }
}

struct Byline {
    position: Position,
    text_size: f64,
}

impl Default for Byline {
    fn default() -> Self {
        Self {
            position: Position::new(0.5, 0.5),
            text_size: 18.0,
        }
    }
}

impl Byline {
    fn preview(
        &mut self,
        ui: &mut Ui,
        id: Id,
        labels: &Labels,
        name: &str,
        percent: impl Fn(f32) -> String,
    ) {
        use egui::emath::Numeric;

        let preview = PositionPreview::new(id, &labels.horizontal, &labels.vertical);
        let size = egui::vec2(ui.available_width(), 160.0);
        let marker = RichText::new(name).size(f32::from_f64(self.text_size));
        let change = preview.show(ui, size, self.position, marker, percent);
        if let Some(Change::Commit { value, .. }) = change {
            self.position = value;
        }
    }
}

pub(super) struct Controls {
    english: Labels,
    german: Labels,
    use_german: bool,
    draft: String,
    applied: String,
    byline: Byline,
    sizes: Scale,
}

impl Controls {
    pub(super) fn try_new() -> Result<Self, Box<dyn Error + Send + Sync>> {
        Ok(Self {
            english: Labels::load("en-GB", include_str!("en-GB.ftl"))?,
            german: Labels::load("de-DE", include_str!("de-DE.ftl"))?,
            use_german: false,
            draft: String::new(),
            applied: String::new(),
            byline: Byline::default(),
            sizes: Scale::try_new(12.0..=32.0, 1.0)?,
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
                        self.byline = Byline::default();
                    }
                });
                let slider = Slider::new(id.with("size"), &labels.text_size, self.sizes);
                let change =
                    slider.show_phased(ui, self.byline.text_size, |n| format!("{n:.0} pt"));
                if let Some(Change::Commit { value, .. }) = change {
                    self.byline.text_size = value;
                }
                ui.label(&labels.position_help);
            } else {
                ui.heading(&labels.preview);
                let (message, name) = if self.applied.is_empty() {
                    (&labels.hint, &labels.marker)
                } else {
                    (&labels.applied, &self.applied)
                };
                status::show(ui, id.with("status"), message);
                self.byline
                    .preview(ui, id.with("position"), labels, name, |n| {
                        let percent = n * 100.0;
                        if self.use_german {
                            format!("{percent:.0} %")
                        } else {
                            format!("{percent:.0}%")
                        }
                    });
            }
        });
    }
}
