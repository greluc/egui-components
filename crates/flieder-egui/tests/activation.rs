//! Immediate activation uses down events, ordinary buttons use cancellable clicks.

use egui::accesskit::Role;
use egui::{
    Event, Id, Key, KeyboardShortcut, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId,
    TouchPhase, Ui,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::{Action, Motion, appearance};

#[derive(Default)]
struct State {
    presses: usize,
    clicks: usize,
    removed: usize,
}

fn controls(ui: &mut Ui, state: &mut State) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Touch, Motion::Reduced);
    state.presses += Action::new(Id::unique("capture"), "Capture").on_press(ui);
    if ui
        .add(Action::new(Id::unique("release"), "Apply"))
        .clicked()
    {
        state.clicks += 1;
    }
    let shortcut = KeyboardShortcut::new(Modifiers::CTRL, Key::Delete);
    if Action::destructive(Id::unique("delete"), "Löschen").command(ui, shortcut, "Strg+Entf") {
        state.removed += 1;
    }
}

const fn pointer(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

const fn finger(pos: Pos2, phase: TouchPhase) -> Event {
    Event::Touch {
        device_id: TouchDeviceId(1),
        id: TouchId(1),
        phase,
        pos,
        force: None,
    }
}

#[test]
fn press_precedes_release_and_touch_pointer_pairs_count_once() {
    let mut host = Harness::builder().build_ui_state(controls, State::default());
    let pos = host.get_by_label("Capture").rect().center();
    host.event(pointer(pos, true));
    host.run();
    assert_eq!(host.state().presses, 1, "press");
    host.event(pointer(pos, false));
    host.run();
    assert_eq!(host.state().presses, 1, "release");
    host.input_mut()
        .events
        .extend([finger(pos, TouchPhase::Start), pointer(pos, true)]);
    host.run();
    assert_eq!(host.state().presses, 2, "one finger");
    host.input_mut()
        .events
        .extend([finger(pos, TouchPhase::End), pointer(pos, false)]);
    host.run();
    host.event(finger(pos, TouchPhase::Start));
    host.run();
    assert_eq!(host.state().presses, 3, "new touch without a pointer");
    host.event(finger(pos, TouchPhase::End));
    host.run();
    let apply = host.get_by_label("Apply").rect().center();
    host.event(pointer(apply, true));
    host.run();
    assert_eq!(host.state().clicks, 0, "ordinary action waits");
    host.event(Event::PointerMoved(pos));
    host.event(pointer(pos, false));
    host.run();
    assert_eq!(host.state().clicks, 0, "drag out cancels");
    assert_eq!(host.state().presses, 3, "drag in never counts");
}

#[test]
fn keyboard_repeats_focus_changes_and_assistive_activation() {
    let mut host = Harness::builder().build_ui_state(controls, State::default());
    host.key_press(Key::Tab);
    host.run();
    for (count, key) in [(1, Key::Space), (2, Key::Enter)] {
        host.key_down(key);
        host.run();
        assert_eq!(host.state().presses, count, "key down");
        host.key_down(key);
        host.run();
        host.key_up(key);
        host.run();
        assert_eq!(host.state().presses, count, "repeat and up");
    }
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().clicks, 1, "focused command");
    host.get_by_label("Capture").click_accesskit();
    host.run();
    assert_eq!(host.state().presses, 3, "assistive click");
    let remove = host.get_by_role_and_label(Role::Button, "Löschen");
    assert_eq!(
        remove.accesskit_node().data().keyboard_shortcut(),
        Some("Strg+Entf"),
        "localised shortcut"
    );
    host.key_press_modifiers(Modifiers::CTRL, Key::Delete);
    host.run();
    assert_eq!(host.state().removed, 1, "shortcut");
}
