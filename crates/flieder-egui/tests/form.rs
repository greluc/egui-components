//! Keyboard, localisation and layout at the public form boundary.

use egui::accesskit::{Invalid, Live, Role};
use egui::{Id, Key, Slider, TextEdit, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Message, Mode, Palette};
use flieder_egui::{Density, Field, Motion, appearance, responsive, status};

#[derive(Default)]
struct Draft {
    title: String,
    german: bool,
    mode: Mode,
}

fn form(ui: &mut Ui, state: &mut Draft) {
    appearance::apply(ui.style_mut(), &Palette::brand(state.mode));
    appearance::layout(ui.style_mut(), Density::Touch, Motion::Reduced);
    let tag = if state.german { "de-DE" } else { "en-GB" };
    let label = if state.german { "Titel" } else { "Title" };
    let error = if state.german {
        "Gib einen Titel ein."
    } else {
        "Enter a title."
    };
    let id = Id::unique("document");
    responsive::panes(ui, 360.0, &[id, id.with("info")], |ui, pane| {
        if pane == id {
            let invalid = state.title.is_empty().then_some(error);
            let input = TextEdit::singleline(&mut state.title).desired_width(f32::INFINITY);
            ui.add(Field::new(id.with("title"), label, input).with_error(invalid));
        } else {
            status::show(ui, id.with("busy"), Message::Busy.resolve(tag, None));
        }
    });
}

#[test]
fn label_error_focus_and_draft_survive_a_layout_change() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(320.0, 700.0))
        .with_context_setup(appearance::install)
        .build_ui_state(form, Draft::default());
    host.key_press(Key::Tab);
    host.run();
    let field = host.get_by_role_and_label(Role::TextInput, "Title");
    let id = field.accesskit_node().id();
    assert!(field.is_focused(), "single tab reaches the edit");
    assert_eq!(
        field.accesskit_node().data().invalid(),
        Some(Invalid::True),
        "invalid state"
    );
    assert_eq!(
        field.accesskit_node().description().as_deref(),
        Some("Enter a title."),
        "reason"
    );
    let busy = host.get_by_role_and_label(Role::Status, "Working");
    assert!(
        busy.rect().top() >= field.rect().bottom(),
        "stack on a phone"
    );
    assert_eq!(
        busy.accesskit_node().live(),
        Live::Polite,
        "status announcement"
    );
    field.type_text("Plan");
    host.run();
    host.state_mut().german = true;
    for mode in Mode::ALL {
        host.state_mut().mode = mode;
        host.set_size(egui::vec2(1240.0, 560.0));
        host.run();
        let field = host.get_by_role_and_label(Role::TextInput, "Titel");
        let busy = host.get_by_role_and_label(Role::Status, "In Arbeit");
        assert!(
            busy.rect().left() >= field.rect().right(),
            "{mode:?} second pane"
        );
        assert!(field.is_focused(), "{mode:?} keep focus");
        assert_eq!(field.accesskit_node().id(), id, "{mode:?} stable identity");
        assert_eq!(
            field.accesskit_node().data().invalid(),
            None,
            "{mode:?} corrected"
        );
        assert_eq!(
            field.accesskit_node().description(),
            None,
            "{mode:?} no stale error"
        );
        assert_eq!(host.state().title, "Plan", "{mode:?} preserve draft");
    }
}

#[test]
fn both_ends_of_a_range_have_localised_keyboard_controls() {
    let mut host = Harness::builder().build_ui_state(
        |ui, bounds: &mut [i32; 2]| {
            let [low, high] = bounds;
            ui.add(Field::new(
                Id::unique("start"),
                "Von",
                Slider::new(low, 0..=*high).show_value(false),
            ));
            ui.add(Field::new(
                Id::unique("end"),
                "Bis",
                Slider::new(high, *low..=10).show_value(false),
            ));
        },
        [4, 5],
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Slider, "Von").is_focused(),
        "first endpoint"
    );
    host.key_press(Key::ArrowRight);
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(*host.state(), [5, 5], "lower handle stops at upper");
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::Slider, "Bis").is_focused(),
        "second endpoint"
    );
}

#[test]
fn long_copy_wraps_and_disabled_fields_remain_identifiable() {
    let label = "Ausführliche Beschreibung der barrierefreien Zugänge am Hauptbahnhof";
    for scale in [1.5, 2.0] {
        let mut value = String::new();
        let host = Harness::builder()
            .with_size(egui::vec2(280.0, 680.0))
            .with_pixels_per_point(scale)
            .build_ui(|ui| {
                ui.add_enabled(
                    false,
                    Field::new(
                        Id::unique("access"),
                        label,
                        TextEdit::multiline(&mut value).desired_width(f32::INFINITY),
                    ),
                );
            });
        let field = host.get_by_label(label);
        assert!(field.accesskit_node().is_disabled(), "disabled at {scale}");
        assert!(field.rect().right() <= 280.0, "edit fits at {scale}");
    }
}
