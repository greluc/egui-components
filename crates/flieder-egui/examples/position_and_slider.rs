//! Run both controls against synthetic events without opening a native window.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Change, InvalidScale, Position, PositionPreview, Scale, Slider};
use flieder_egui::{Action, Motion, appearance};

struct Value<T> {
    confirmed: T,
    draft: Option<T>,
}

impl<T> Value<T> {
    const fn new(confirmed: T) -> Self {
        Self {
            confirmed,
            draft: None,
        }
    }

    fn apply(&mut self, event: Option<Change<T>>) {
        match event {
            Some(Change::Preview(value)) => self.draft = Some(value),
            Some(Change::Commit { value, .. }) => {
                self.confirmed = value;
                self.draft = None;
            }
            Some(Change::Revert) => self.draft = None,
            _ => {}
        }
    }
}

struct Sample {
    id: Id,
    location: Value<Position>,
    length: Value<f64>,
}

impl Sample {
    const fn new(id: Id) -> Self {
        Self {
            id,
            location: Value::new(Position::new(0.25, 0.75)),
            length: Value::new(100.0),
        }
    }

    fn show(&mut self, ui: &mut Ui, scale: Scale, name: &str) {
        let marker = PositionPreview::new(self.id.with("position"), "Across", "Down");
        let size = egui::vec2(ui.available_width(), 160.0);
        let location = marker.show(ui, size, self.location.confirmed, name, |n| {
            format!("{:.0}%", n * 100.0)
        });
        self.location.apply(location);

        let slider = Slider::new(self.id.with("length"), "Length", scale);
        let length = slider.show_phased(ui, self.length.confirmed, |n| format!("{n} mm"));
        self.length.apply(length);
        if ui
            .add(Action::new(self.id.with("reset"), "Reset"))
            .clicked()
        {
            *self = Self::new(self.id.with("next"));
        }
    }
}

fn main() -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=300.0, 2.0)?;
    let samples = [
        Sample::new(Id::unique("first")),
        Sample::new(Id::unique("second")),
    ];
    let mut host = Harness::builder()
        .with_size(egui::vec2(920.0, 640.0))
        .with_context_setup(appearance::install)
        .build_ui_state(
            move |ui, [first, second]: &mut [Sample; 2]| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::Dark,
                    Density::Comfortable,
                    Motion::Reduced,
                );
                ui.columns_const(|[left, right]| {
                    first.show(left, scale, "First");
                    second.show(right, scale, "Second");
                });
            },
            samples,
        );

    host.key_press(Key::Tab);
    host.key_press(Key::End);
    host.run();
    let [first, second] = host.state();
    assert_eq!(
        first.location.draft,
        Some(Position::new(1.0, 0.75)),
        "local draft"
    );
    assert_eq!(
        first.location.confirmed, second.location.confirmed,
        "still unconfirmed"
    );
    host.key_press(Key::Escape);
    host.run();
    let [first, _] = host.state();
    assert!(first.location.draft.is_none(), "discarded");
    host.key_press(Key::Home);
    host.key_press(Key::Enter);
    host.run();
    let [first, second] = host.state();
    assert_eq!(
        first.location.confirmed,
        Position::new(0.0, 0.75),
        "accepted"
    );
    assert_ne!(
        second.location.confirmed, first.location.confirmed,
        "independent samples"
    );
    if let Some(length) = host
        .query_all_by_role_and_label(Role::Slider, "Length")
        .next()
    {
        length.increment_accesskit();
    }
    host.run();
    let [first, second] = host.state();
    assert_eq!(
        (first.length.confirmed, second.length.confirmed),
        (102.0, 100.0),
        "single adjustment"
    );
    if let Some(reset) = host.query_all_by_label("Reset").next() {
        reset.click();
    }
    host.run();
    let [first, second] = host.state();
    assert_eq!(
        first.location.confirmed, second.location.confirmed,
        "external reset"
    );
    assert!(first.length.confirmed.eq(&100.0), "default length");
    Ok(())
}
