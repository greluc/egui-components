//! Synthetic host input, independent of ordinary modal actions.

use egui::accesskit::Role;
use egui::{
    Align, Align2, Event, FontId, Id, Key, Layout, Modifiers, PointerButton, Pos2, Rect, Shape,
    TouchDeviceId, TouchId, TouchPhase, Ui, Vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::{Action, Density, Motion, ViewTheme, dialog, first_presses, protected_surface};

#[test]
fn the_protected_heading_leaves_the_target_and_focus_margin_free() {
    let mut host = Harness::builder().with_size([800.0, 600.0]).build_ui(|ui| {
        ViewTheme::new(Palette::default(), Density::Touch, Motion::Reduced).apply(ui.style_mut());
        let guard = Id::unique("guard");
        let result = protected_surface::show(
            ui,
            guard,
            54.0,
            Layout::right_to_left(Align::Center),
            |strip| {
                strip.button(
                    guard.with(1),
                    Vec2::new(120.0, 48.0),
                    LABEL,
                    None,
                    |_, _| {},
                )?;
                strip.summary("Project", "Context", "Simulation");
                Ok(())
            },
            |ui| {
                ui.label("Work");
            },
        );
        if let Err(error) = result {
            ui.label(error.to_string());
        }
    });
    host.run();
    let target = host.get_by_label(LABEL).rect();
    let status = host.get_by_label("Simulation").rect();
    assert!(status.right() + 11.9 <= target.left(), "separate status");
    assert!(
        host.get_by_label("Project").rect().left() < 36.0,
        "project at the start"
    );
    assert!(
        host.get_by_label("Work").rect().top() > target.bottom(),
        "work below"
    );
}

const LABEL: &str = "Pause capture";
const SHORTCUT: &str = "Shift+F8";

#[derive(Default)]
struct State {
    mode: Mode,
    modal: bool,
    host_presses: usize,
    ordinary: usize,
    navigation: usize,
    custom: usize,
    rect: Option<Rect>,
    topmost: bool,
    error: Option<protected_surface::Error>,
}

fn draw(ui: &mut Ui, state: &mut State) {
    let view = ViewTheme::new(Palette::brand(state.mode), Density::Touch, Motion::Reduced);
    view.apply(ui.style_mut());
    let id = Id::unique("capture");
    let ink = ui.visuals().text_color();
    let result = protected_surface::show(
        ui,
        id,
        48.0,
        Layout::left_to_right(Align::Center),
        |strip| {
            let pause = strip.button(
                id.with("pause"),
                egui::vec2(180.0, 48.0),
                LABEL,
                Some(SHORTCUT),
                |painter, response| {
                    painter.text(
                        response.rect.center(),
                        Align2::CENTER_CENTER,
                        LABEL,
                        FontId::proportional(16.0),
                        ink,
                    );
                },
            )?;
            strip.remaining(|ui| {
                state.navigation += Action::new(id.with("tools"), "Tools").on_press(ui);
            });
            Ok(pause)
        },
        |ui| {
            state.ordinary += Action::new(id.with("ordinary"), "Ordinary").on_press(ui);
            let custom = ui.add(Action::new(id.with("custom"), "Custom"));
            state.custom += first_presses(ui, &custom);
            state.modal = dialog::preview(ui, &custom, state.modal, "Preview", "Close", |ui| {
                ui.label("Details");
            });
        },
    );
    let target = match result {
        Ok(target) => target,
        Err(error) => {
            state.error = Some(error);
            state.rect = None;
            return;
        }
    };
    state.error = None;
    state.rect = Some(target.rect);
    state.topmost = ui.ctx().layer_id_at(target.rect.center()) == Some(target.layer_id)
        && ui.memory(|memory| memory.allows_interaction(target.layer_id));
    state.host_presses += ui.input(|input| {
        let mut count =
            input.num_accesskit_action_requests(target.id, egui::accesskit::Action::Click);
        let mut fingers = Vec::new();
        let mut pointers = Vec::new();
        for event in &input.events {
            if let Event::Touch {
                phase: TouchPhase::Start,
                pos,
                ..
            } = event
                && target.rect.contains(*pos)
            {
                fingers.push(*pos);
            }
            if let Event::PointerButton {
                pressed: true,
                button: PointerButton::Primary,
                pos,
                ..
            } = event
                && target.rect.contains(*pos)
            {
                pointers.push(*pos);
            }
            let shortcut = matches!(event,
                Event::Key { key: Key::F8, pressed: true, repeat: false, modifiers, .. }
                if *modifiers == Modifiers::SHIFT
            );
            count += usize::from(shortcut);
        }
        for finger in &fingers {
            if let Some(index) = pointers.iter().position(|pos| pos == finger) {
                pointers.swap_remove(index);
            }
        }
        count + fingers.len() + pointers.len()
    });
}

const fn pointer(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn a_dialog_blocks_ordinary_actions_but_preserves_the_host_target() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(draw, State::default());
    host.run();
    let rect = host.get_by_label(LABEL).rect();
    host.state_mut().modal = true;
    host.run();
    assert!(host.state().topmost, "the target is above the modal layer");
    let target = host.get_by_role_and_label(Role::Button, LABEL);
    assert!(!target.accesskit_node().is_disabled(), "enabled target");
    assert_eq!(target.rect(), rect, "stable bounds");
    assert_eq!(
        target.accesskit_node().data().keyboard_shortcut(),
        Some(SHORTCUT),
        "host shortcut"
    );
    assert!(
        host.get_by_label("Close").rect().top() >= rect.bottom(),
        "reserved strip"
    );
    assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
        Shape::Text(text) if text.galley.text() == LABEL && clip.clip_rect.contains_rect(text.visual_bounding_rect())
    )), "fully visible caption");
    let tools = host.get_by_label("Tools");
    assert!(
        tools.rect().left() > rect.right(),
        "navigation leaves the target free"
    );
    assert!(
        tools.accesskit_node().is_disabled(),
        "no navigation through the modal"
    );
    for label in ["Ordinary", "Custom", "Tools"] {
        host.get_by_label(label).click_accesskit();
        host.run();
    }
    assert_eq!(host.state().navigation, 0, "no command through the dialog");
    assert_eq!(
        (host.state().ordinary, host.state().custom),
        (0, 0),
        "modal lock"
    );
    host.event(pointer(rect.center(), true));
    host.run();
    assert_eq!(host.state().host_presses, 1, "raw pointer down");
    host.event(pointer(rect.center(), false));
    host.run();
    assert_eq!(host.state().host_presses, 1, "release is a host decision");
    host.get_by_label(LABEL).click_accesskit();
    host.run();
    assert_eq!(host.state().host_presses, 2, "assistive click");
    host.key_press_modifiers(Modifiers::SHIFT, Key::F8);
    host.run();
    assert_eq!(host.state().host_presses, 3, "independent shortcut");
    host.input_mut().events.extend([
        pointer(rect.center(), true),
        Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(2),
            phase: TouchPhase::Start,
            pos: rect.center(),
            force: None,
        },
    ]);
    host.run();
    assert_eq!(
        host.state().host_presses,
        4,
        "touch and emulated pointer count once"
    );
    host.event(pointer(rect.center(), false));
    host.run();
    assert_eq!(host.state().host_presses, 4, "paired release");
    assert!(host.state().modal, "press does not dismiss the preview");
    host.key_press(Key::Escape);
    host.run();
    host.get_by_label("Ordinary").click_accesskit();
    host.get_by_label("Custom").click_accesskit();
    host.run();
    assert_eq!(host.state().navigation, 0, "no command through the dialog");
    assert_eq!(
        (host.state().ordinary, host.state().custom),
        (1, 1),
        "ordinary input restored"
    );
}

#[test]
fn a_clipped_target_never_enters_the_accessibility_tree() {
    let mut host = Harness::builder()
        .with_size(Vec2::new(120.0, 300.0))
        .build_ui_state(draw, State::default());
    host.run();
    assert!(host.state().rect.is_none(), "insufficient width");
    assert_eq!(
        host.state().error,
        Some(protected_surface::Error::InsufficientSpace),
        "layout error"
    );
    assert!(host.query_by_label(LABEL).is_none(), "no partial target");
    host.set_size(Vec2::new(400.0, 300.0));
    for mode in Mode::ALL {
        host.state_mut().mode = mode;
        host.state_mut().modal = true;
        host.run();
        assert!(
            host.state().topmost,
            "resized target above dialog in {mode:?}"
        );
        assert_eq!(
            host.get_by_label(LABEL).rect().size(),
            egui::vec2(180.0, 48.0),
            "{mode:?} target"
        );
    }
}

#[test]
fn invalid_surfaces_never_publish_host_geometry() {
    use protected_surface::Error;

    for (name, width, height, enabled, expected) in [
        (" ", 100.0, 48.0, true, Error::BlankName),
        (LABEL, 47.0, 48.0, true, Error::InvalidSize),
        (LABEL, f32::NAN, 48.0, true, Error::InvalidSize),
        (LABEL, 100.0, f32::INFINITY, true, Error::InvalidSize),
        (LABEL, 100.0, 260.0, true, Error::InsufficientSpace),
        (LABEL, 100.0, 48.0, false, Error::Unavailable),
    ] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 300.0))
            .build_ui_state(
                |ui, error| {
                    let view = ViewTheme::new(Palette::default(), Density::Touch, Motion::Reduced);
                    view.apply(ui.style_mut());
                    if !enabled {
                        ui.disable();
                    }
                    let id = Id::unique("invalid");
                    *error = protected_surface::show(
                        ui,
                        id,
                        height,
                        Layout::top_down(Align::Min),
                        |strip| {
                            strip.button(
                                id.with("target"),
                                egui::vec2(width, height),
                                name,
                                None,
                                |_, _| {},
                            )
                        },
                        |_| {},
                    )
                    .err();
                },
                None,
            );
        host.run();
        assert_eq!(
            *host.state(),
            Some(expected),
            "bounds for {width} x {height}"
        );
        assert!(host.query_by_label(LABEL).is_none(), "invalid target");
    }
}
