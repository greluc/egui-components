//! Behaviour at the widget boundary, including relabelling and layout changes.

use std::num::FpCategory;

use egui::accesskit::{Role, Toggled};
use egui::{Color32, Id, Key, Rect, Shape, Stroke, StrokeKind, Style};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Message, Mode, Palette, Preference, Rgb};
use flieder_egui::{Action, Density, Motion, appearance, mode_picker};

#[derive(Default)]
struct State {
    selected: bool,
    choice: Preference,
}

#[test]
fn primary_outline_and_keyboard_focus_use_accent_while_selection_uses_its_own_ink() {
    let accent = Stroke::new(2.0, Color32::LIGHT_BLUE);
    let selected = Stroke::new(2.0, Color32::BLACK);
    let palette = Palette::default();
    let fill = appearance::colour(palette.accent_fill);
    let mut ui = Harness::new_ui(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.active.bg_stroke = accent;
        visuals.selection.stroke = selected;
        ui.add(Action::primary(Id::unique("save"), "Save", &palette));
        ui.add(Action::toggle(Id::unique("music"), "Music", true));
    });
    ui.key_press(Key::Tab);
    ui.run();
    let shapes = &ui.output().shapes;
    assert!(
        shapes
            .iter()
            .any(|entry| matches!(&entry.shape, Shape::Rect(rect)
            if rect.stroke_kind == StrokeKind::Outside && rect.stroke == accent)),
        "keyboard focus needs an outline visible on the surrounding surface"
    );
    assert!(
        shapes
            .iter()
            .any(|entry| matches!(&entry.shape, Shape::Rect(rect)
            if rect.fill == fill && rect.stroke == accent)),
        "primary outline must contrast with the surrounding surface"
    );
    assert!(
        shapes.iter().any(
            |entry| matches!(&entry.shape, Shape::LineSegment { stroke, .. }
            if *stroke == selected)
        ),
        "selected underline must contrast with the selection fill"
    );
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
    assert!(
        ui.get_by_label("Off").is_focused(),
        "tab reaches the toggle"
    );
    ui.key_press(Key::Enter);
    ui.run();
    let button = ui.get_by_label("Ein");
    assert!(button.is_focused(), "relabelling preserves focus");
    assert_eq!(
        button.accesskit_node().role(),
        Role::Button,
        "expose the command"
    );
    assert_eq!(
        button.accesskit_node().toggled(),
        Some(Toggled::True),
        "announce selection"
    );
    ui.get_by_label("Ein").click();
    ui.run();
    assert!(
        !ui.state().selected,
        "a pointer click toggles the setting off"
    );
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
        assert!(
            ui.get_by_label(label).accesskit_node().is_disabled(),
            "announce unavailable controls"
        );
        ui.key_press(Key::Tab);
        ui.run();
        assert!(
            ui.get_by_label("Apply").is_focused(),
            "tab skips disabled actions"
        );
    }
    assert!(
        available.expand(1.0).contains_rect(bounds),
        "fit {bounds:?} within {available:?}"
    );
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
        let label = Message::for_preference(choice).resolve("en-GB", None);
        ui.get_by_label(label).click_accesskit();
        ui.run();
        assert_eq!(
            ui.state().choice,
            choice,
            "choose {mode:?} through AccessKit"
        );
        assert_eq!(
            ui.get_by_label(label).accesskit_node().toggled(),
            Some(Toggled::True),
            "announce {mode:?} as selected"
        );
        assert_eq!(
            choice.resolve(Some(Mode::DarkContrast), Mode::Dark),
            mode,
            "honour fixed {mode:?}"
        );
    }
    ui.get_by_label("Follow system").click_accesskit();
    ui.step();
    let active = ui
        .query_all_by_role(Role::Button)
        .filter(|node| node.accesskit_node().toggled() == Some(Toggled::True))
        .count();
    assert_eq!(
        active, 1,
        "announce exactly one choice even in the event frame"
    );
    ui.run();
    assert_eq!(
        ui.state().choice,
        Preference::System,
        "switch back to the platform setting"
    );
    assert_eq!(
        Preference::System.resolve(None, Mode::Light),
        Mode::Light,
        "use the host fallback"
    );
    assert_eq!(
        Preference::System.resolve(Some(Mode::LightContrast), Mode::Dark),
        Mode::LightContrast,
        "follow platform contrast"
    );
}

#[test]
fn density_motion_and_colour_are_independent() {
    let mut style = Style::default();
    for density in [Density::Compact, Density::Comfortable, Density::Touch] {
        appearance::layout(&mut style, density, Motion::Reduced);
        appearance::apply(&mut style, &Palette::new(Mode::LightContrast, Rgb::TEAL));
        assert_eq!(
            style.animation_time.classify(),
            FpCategory::Zero,
            "no transitions at {density:?}"
        );
        assert_eq!(
            style.scroll_animation.duration.max.classify(),
            FpCategory::Zero,
            "no animated scrolling at {density:?}"
        );
        assert!(
            style.spacing.interact_size.y >= 28.0,
            "minimum height at {density:?}"
        );
    }
    appearance::layout(&mut style, Density::Comfortable, Motion::Standard);
    assert!(style.animation_time > 0.0, "restore standard transitions");
    assert!(
        (style.spacing.interact_size.y - 36.0).abs() < f32::EPSILON,
        "restore comfortable height"
    );
}

#[test]
fn frameless_host_keeps_the_selected_toggle_legible_and_stable() {
    let palette = Palette::new(Mode::DarkContrast, Rgb::VIOLET);
    let mut harness = Harness::builder().build_ui_state(
        |ui, selected: &mut bool| {
            ui.visuals_mut().button_frame = false;
            appearance::apply(ui.style_mut(), &palette);
            ui.add(Action::toggle(Id::unique("music"), "Music", *selected));
            assert!(!ui.visuals().button_frame, "preserve the host preference");
        },
        false,
    );
    let initial = harness.get_by_label("Music").rect();
    *harness.state_mut() = true;
    harness.run();
    let shapes = &harness.output().shapes;
    assert!(
        shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.fill == appearance::colour(palette.accent)
                && frame.rect.contains(initial.center())
        )),
        "selected ink requires its contrasting background"
    );
    assert_eq!(
        harness.get_by_label("Music").rect(),
        initial,
        "stable toggle bounds"
    );
}
