//! Independent, inert gallery samples of the control size picker.

use egui::accesskit::Role;
use egui::{Event, Id, Key, Modifiers, PointerButton, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::density_picker;
use flieder_egui::design::{Capabilities, DensityPreference as Choice, Mode, Palette};
use flieder_egui::segmented::{self, Kind, Preview, PreviewState, Segment};
use flieder_egui::{Density, Motion, ViewTheme};

const fn english(option: Choice) -> &'static str {
    match option {
        Choice::Automatic => "Automatic",
        Choice::Compact => "Compact",
        Choice::Comfortable => "Comfortable",
        Choice::Touch => "Touch",
        _ => "Other",
    }
}

#[test]
fn the_drawn_focus_never_replaces_keyboard_focus() {
    let mut host = Harness::new_ui(|ui| {
        let _button = ui.button("Settings");
        density_picker::preview(
            ui,
            Id::unique("example"),
            "Control size",
            Preview {
                selected: Choice::Automatic,
                target: Choice::Compact,
                state: PreviewState::Focused,
            },
            Capabilities::Hybrid,
            Density::Comfortable,
            english,
        );
        let _button = ui.button("Next");
    });
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label("Settings").is_focused(), "real focus");
    let sample = host.get_by_role_and_label(Role::RadioButton, "Compact");
    assert!(!sample.is_focused(), "paint only");
    assert!(sample.accesskit_node().is_disabled(), "inert sample");
    sample.click_accesskit();
    host.run();
    assert!(host.get_by_label("Settings").is_focused(), "no activation");
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label("Next").is_focused(), "no new tab stop");
}

const STATES: [PreviewState; 5] = [
    PreviewState::Rest,
    PreviewState::Hovered,
    PreviewState::Pressed,
    PreviewState::Focused,
    PreviewState::Disabled,
];

const fn german(option: Choice) -> &'static str {
    match option {
        Choice::Automatic => "Automatisch",
        Choice::Compact => "Kompakt",
        Choice::Comfortable => "Komfortabel",
        Choice::Touch => "Touch",
        _ => "Andere",
    }
}

type Label = fn(Choice) -> &'static str;

const fn sample(state: PreviewState) -> Preview<Choice> {
    Preview {
        selected: Choice::Automatic,
        target: Choice::Compact,
        state,
    }
}

fn picker(ui: &mut Ui, label: Label, state: PreviewState, live: bool) {
    let id = Id::unique("size");
    let devices = Capabilities::Touch;
    let desktop = Density::Comfortable;
    if !live {
        density_picker::preview(ui, id, "Example", sample(state), devices, desktop, label);
        return;
    }
    let chosen = if state == PreviewState::Disabled {
        let summary = format!("{} · {}", label(Choice::Automatic), label(Choice::Touch));
        segmented::show(
            ui,
            id,
            "Example",
            Kind::Text,
            Choice::Automatic,
            &[
                Segment::new(Choice::Automatic, &summary),
                Segment::new(Choice::Compact, label(Choice::Compact)).disabled(),
                Segment::new(Choice::Comfortable, label(Choice::Comfortable)),
                Segment::new(Choice::Touch, label(Choice::Touch)),
            ],
        )
    } else {
        density_picker::show(
            ui,
            id,
            "Example",
            Choice::Automatic,
            devices,
            desktop,
            label,
        )
    };
    assert!(chosen.is_none(), "no activation during feedback");
}

fn interact(host: &mut Harness<'_, bool>, state: PreviewState, target: &str) {
    match state {
        PreviewState::Hovered => host.get_by_label(target).hover(),
        PreviewState::Pressed => {
            let pos = host.get_by_label(target).rect().center();
            host.event(Event::PointerMoved(pos));
            host.event(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            });
        }
        PreviewState::Focused => {
            host.key_press(Key::Tab);
            host.run();
            host.key_press(Key::ArrowRight);
        }
        PreviewState::Disabled | PreviewState::Rest => host.event(Event::PointerGone),
        _ => return,
    }
    host.run();
}

#[test]
fn each_sample_matches_the_live_paint_and_leaves_the_other_view_unchanged() {
    for mode in Mode::ALL {
        for label in [english as Label, german] {
            for state in STATES {
                let mut host = Harness::builder()
                    .with_size(egui::vec2(210.0, 620.0))
                    .with_pixels_per_point(1.5)
                    .build_ui_state(
                        move |ui, live: &mut bool| {
                            let theme = ViewTheme::new(
                                Palette::brand(mode),
                                Density::Touch,
                                Motion::Reduced,
                            );
                            theme.scope(ui, Id::unique("first"), |ui| {
                                picker(ui, label, state, *live);
                            });
                            let other = ViewTheme::new(
                                Palette::brand(Mode::Dark),
                                Density::Comfortable,
                                Motion::Reduced,
                            );
                            other.scope(ui, Id::unique("second"), |ui| {
                                let _change = segmented::show(
                                    ui,
                                    Id::unique("zoom"),
                                    "Zoom",
                                    Kind::Numbers,
                                    1,
                                    &[Segment::new(1, "100%"), Segment::new(2, "200%")],
                                );
                            });
                        },
                        false,
                    );
                let target = label(Choice::Compact);
                let selected = format!("{} · {}", label(Choice::Automatic), label(Choice::Touch));
                let automatic = host.get_by_label(&selected);
                assert!(
                    automatic.accesskit_node().is_selected() == Some(true),
                    "selected"
                );
                assert!(
                    host.get_by_label(label(Choice::Touch)).rect().top()
                        >= automatic.rect().bottom(),
                    "wrapped"
                );
                assert!(
                    !host.get_by_label(target).is_focused(),
                    "sample cannot own keyboard focus"
                );
                let painted = host.output().shapes.clone();
                *host.state_mut() = true;
                host.run();
                interact(&mut host, state, target);
                assert_eq!(
                    host.get_by_label(target).is_focused(),
                    state == PreviewState::Focused,
                    "keyboard target"
                );
                assert!(
                    host.output().shapes == painted,
                    "{state:?} {mode:?} {target}"
                );
                assert!(
                    host.get_by_label("100%").accesskit_node().is_selected() == Some(true),
                    "other view"
                );
            }
        }
    }
}

#[test]
fn all_five_groups_coexist_and_ignore_the_pointer() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(480.0, 1000.0))
        .build_ui(|ui| {
            for state in STATES {
                density_picker::preview(
                    ui,
                    Id::unique(("example", state)),
                    &format!("{state:?}"),
                    sample(state),
                    Capabilities::Hybrid,
                    Density::Comfortable,
                    english,
                );
            }
        });
    let painted = host.output().shapes.clone();
    for state in STATES {
        let name = format!("{state:?}");
        let group = host.get_by_role_and_label(Role::RadioGroup, &name);
        let target = group.get_by_label("Compact");
        assert!(!target.is_focused(), "inert {state:?}");
        target.hover();
        host.run();
        assert!(host.output().shapes == painted, "fixed {state:?}");
        host.get_by_role_and_label(Role::RadioGroup, &name)
            .get_by_label("Compact")
            .click();
        host.run();
        assert!(host.output().shapes == painted, "no selection from click");
    }
}
