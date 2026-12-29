//! Edit an optional measurement and apply it once with the safe form action.

use egui::{Event, Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Density, Mode};
use flieder_egui::dialog::{self, Choice, Outcome};
use flieder_egui::inputs::{InvalidScale, Number, NumberEvent, Scale};
use flieder_egui::{Action, Motion, appearance};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Command {
    Apply,
    Cancel,
}

#[derive(Default)]
struct Draft {
    text: String,
    value: Option<f64>,
    error: Option<&'static str>,
}

impl Draft {
    fn show(&mut self, ui: &mut Ui, scale: Scale) -> bool {
        let field = Number::new(Id::unique("length"), "Length", scale)
            .hint("Use millimetres or leave blank")
            .placeholder("No length")
            .clearable()
            .error(self.error);
        let parse = |text: &str| text.trim().trim_end_matches(" mm").parse().ok();
        let event = field.show_optional(ui, &mut self.text, self.value, parse, format_length);
        if let Some(event) = event {
            self.error = None;
            if let NumberEvent::Commit(value) = event {
                self.value = Some(value);
            } else if event == NumberEvent::Cleared {
                self.value = None;
            } else if let NumberEvent::Invalid(_) = event {
                self.error = Some("Enter a length from 0 to 200 mm");
            }
        }
        self.error.is_none()
    }
}

fn format_length(value: f64) -> String {
    format!("{value} mm")
}

#[derive(Default)]
struct Sample {
    saved: Option<f64>,
    draft: Option<Draft>,
}

fn draw(ui: &mut Ui, sample: &mut Sample, scale: Scale) {
    let palette = appearance::brand(ui.style_mut(), Mode::Light, Density::Touch, Motion::Reduced);
    let opener = ui.add(Action::new(Id::unique("edit"), "Edit length"));
    if opener.clicked() {
        sample.draft = Some(Draft {
            text: sample.saved.map_or_default(format_length),
            value: sample.saved,
            error: None,
        });
    }
    let actions = [
        Choice::primary(Command::Apply, "Apply", &palette),
        Choice::cancel(Command::Cancel, "Cancel"),
    ];
    let outcome = dialog::form(
        ui,
        &opener,
        sample.draft.is_some(),
        "Dimensions",
        &actions,
        |ui| {
            sample
                .draft
                .as_mut()
                .is_some_and(|draft| draft.show(ui, scale))
        },
    );
    if outcome != Outcome::Pending
        && let Some(draft) = sample.draft.take()
        && outcome == Outcome::Chosen(Command::Apply)
    {
        sample.saved = draft.value;
    }
}

fn main() -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=200.0, 0.5)?;
    let mut host = Harness::builder()
        .with_context_setup(appearance::install)
        .build_ui_state(move |ui, sample| draw(ui, sample, scale), Sample::default());
    host.get_by_label("Edit length").click();
    host.run();
    host.event(Event::Text("0".into()));
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().saved, Some(0.0), "zero is a length");
    assert!(
        host.get_by_label("Edit length").is_focused(),
        "focus restored"
    );
    Ok(())
}
