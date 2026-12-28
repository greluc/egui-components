//! Behaviour at the widget boundary, including relabelling and layout changes.

use egui::accesskit::{Role, Toggled};
use egui::{Id, Key, Rect, Style};
use egui_components::design::{Mode, Palette, Preference, Rgb};
use egui_components::{Action, Density, Motion, appearance, mode_picker};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

#[derive(Default)]
struct State {
    selected: bool,
    choice: Preference,
}

#[test]
fn toggle_keeps_focus_when_content_above_it_and_language_change() {
    let mut ui = Harness::builder().build_ui_state(
        |ui, state: &mut State| {
            if state.selected {
                ui.label("An additional line");
            }
            let label = if state.selected { "Ein" } else { "Off" };
            if ui
                .add(Action::toggle(Id::unique("sound"), label, state.selected))
                .clicked()
            {
                state.selected = !state.selected;
            }
        },
        State::default(),
    );
    ui.key_press(Key::Tab);
    ui.run();
    assert!(ui.get_by_label("Off").is_focused());
    ui.key_press(Key::Enter);
    ui.run();
    let button = ui.get_by_label("Ein");
    assert!(button.is_focused());
    assert_eq!(button.accesskit_node().role(), Role::Button);
    assert_eq!(button.accesskit_node().toggled(), Some(Toggled::True));
    ui.get_by_label("Ein").click();
    ui.run();
    assert!(!ui.state().selected);
}

#[test]
fn a_disabled_action_wraps_and_does_not_consume_tab() {
    let mut bounds = Rect::NOTHING;
    let mut available = Rect::NOTHING;
    let label = "A confirmation label that wraps across several lines when the window is narrow";
    {
        let mut ui = Harness::builder()
            .with_pixels_per_point(1.5)
            .with_size(egui::vec2(180.0, 340.0))
            .build_ui(|ui| {
                available = ui.available_rect_before_wrap();
                bounds = ui
                    .add_enabled(false, Action::new(Id::unique("disabled"), label))
                    .rect;
                ui.add(Action::primary(
                    Id::unique("apply"),
                    "Apply",
                    &Palette::default(),
                ));
            });
        assert!(ui.get_by_label(label).accesskit_node().is_disabled());
        ui.key_press(Key::Tab);
        ui.run();
        assert!(ui.get_by_label("Apply").is_focused());
    }
    assert!(available.expand(1.0).contains_rect(bounds));
    assert!(bounds.height() > 36.0, "wrapped label occupies {bounds:?}");
}

#[test]
fn system_and_manual_modes_remain_distinct_in_the_picker() {
    let mut ui = Harness::builder().build_ui_state(
        |ui, state: &mut State| {
            mode_picker::show(ui, Id::unique("mode"), &mut state.choice, |message| {
                message.resolve("en-GB", None)
            });
        },
        State::default(),
    );
    for mode in Mode::ALL {
        let choice = Preference::Fixed(mode);
        let label = egui_components::design::Message::for_preference(choice).resolve("en-GB", None);
        ui.get_by_label(label).click_accesskit();
        ui.run();
        assert_eq!(ui.state().choice, choice);
        assert_eq!(
            ui.get_by_label(label).accesskit_node().toggled(),
            Some(Toggled::True)
        );
        assert_eq!(choice.resolve(Some(Mode::DarkContrast), Mode::Dark), mode);
    }
    assert_eq!(Preference::System.resolve(None, Mode::Light), Mode::Light);
    assert_eq!(
        Preference::System.resolve(Some(Mode::LightContrast), Mode::Dark),
        Mode::LightContrast
    );
}

#[test]
fn density_motion_and_colour_are_independent() {
    let mut style = Style::default();
    for density in [Density::Compact, Density::Comfortable, Density::Touch] {
        appearance::layout(&mut style, density, Motion::Reduced);
        appearance::apply(&mut style, &Palette::new(Mode::LightContrast, Rgb::TEAL));
        assert_eq!(style.animation_time, 0.0);
        assert_eq!(style.scroll_animation.duration.max, 0.0);
        assert!(style.spacing.interact_size.y >= 28.0);
    }
    appearance::layout(&mut style, Density::Comfortable, Motion::Standard);
    assert!(style.animation_time > 0.0);
    assert_eq!(style.spacing.interact_size.y, 36.0);
}
