//! Two independently routed targets, with text measured at the current scale.

use egui::accesskit::Role;
use egui::{Align2, FontId, Id, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{ControlRole, Palette};
use flieder_egui::protected_surface::{self, Button};
use flieder_egui::{Action, ControlLayout, Density, Motion, ViewTheme, dialog};

const PAUSE: &str = "Pause recording in the whole workspace";
const RESUME: &str = "Resume recording in the whole workspace";

#[derive(Default)]
struct State {
    large: bool,
    activations: [usize; 2],
    font: FontId,
    modal: bool,
}

fn draw(ui: &mut Ui, state: &mut State) {
    ViewTheme::new(Palette::default(), Density::Touch, Motion::Reduced).apply(ui.style_mut());
    if state.large {
        ui.style_mut().override_font_id = Some(FontId::proportional(42.0));
    }
    state.font = ControlLayout::new(ui, ControlRole::Action).font;
    let id = Id::unique("capture");
    let buttons = [
        Button::new(id.with("pause"), PAUSE)
            .alternatives("Pause capture", Some("Pause"))
            .shortcut("Shift+F8"),
        Button::new(id.with("resume"), RESUME)
            .alternatives("Resume capture", Some("Play"))
            .shortcut("Shift+F9"),
    ];
    let ink = ui.visuals().text_color();
    let targets = protected_surface::pair(
        ui,
        id,
        buttons,
        |painter, response, text| {
            let pos = Align2::CENTER_CENTER
                .anchor_size(response.rect.center(), text.size())
                .min;
            painter.galley(pos, text, ink);
        },
        |ui| {
            let opener = ui.add(Action::new(id.with("opener"), "Open"));
            state.modal = dialog::preview(ui, &opener, state.modal, "Preview", "Close", |_| {});
        },
    );
    if let Ok(targets) = targets {
        for (target, count) in targets.iter().zip(&mut state.activations) {
            *count += ui.input(|input| {
                input.num_accesskit_action_requests(target.id, egui::accesskit::Action::Click)
            });
        }
    }
}

#[test]
fn each_stage_keeps_full_names_font_and_independent_activation() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(1000.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(
            draw,
            State {
                modal: true,
                ..State::default()
            },
        );
    for (width, large, stacked, labels) in [
        (1000.0, false, false, [PAUSE, RESUME]),
        (400.0, false, false, ["Pause capture", "Resume capture"]),
        (200.0, false, false, ["Pause", "Play"]),
        (400.0, true, false, ["Pause", "Play"]),
        (210.0, true, true, ["Pause", "Play"]),
        (1000.0, false, false, [PAUSE, RESUME]),
    ] {
        host.state_mut().large = large;
        host.set_size(egui::vec2(width, 300.0));
        host.run();
        let pause = host.get_by_role_and_label(Role::Button, PAUSE);
        let resume = host.get_by_role_and_label(Role::Button, RESUME);
        assert_eq!(
            pause.accesskit_node().data().keyboard_shortcut(),
            Some("Shift+F8"),
            "first shortcut"
        );
        assert_eq!(
            resume.accesskit_node().data().keyboard_shortcut(),
            Some("Shift+F9"),
            "second shortcut"
        );
        assert!(!pause.rect().intersects(resume.rect()), "disjoint controls");
        assert_eq!(
            pause.rect().bottom() < resume.rect().top(),
            stacked,
            "placement at {width}"
        );
        for target in [&pause, &resume] {
            assert!(!target.accesskit_node().is_disabled(), "enabled target");
            assert!(
                target.rect().height() >= Density::Touch.target(),
                "full touch height"
            );
            assert!(
                target.rect().bottom() <= host.get_by_label("Close").rect().top(),
                "dialog clearance"
            );
        }
        for label in labels {
            assert!(
                host.output().shapes.iter().any(|clip| {
                    let Shape::Text(text) = &clip.shape else {
                        return false;
                    };
                    text.galley.text() == label
                        && clip.clip_rect.contains_rect(text.visual_bounding_rect())
                        && text
                            .galley
                            .job
                            .sections
                            .first()
                            .is_some_and(|section| section.format.font_id == host.state().font)
                }),
                "visible {label} at {width}, large={large}"
            );
        }
        let [first, second] = host.state().activations;
        pause.click_accesskit();
        host.run();
        assert_eq!(host.state().activations, [first + 1, second], "only first");
        host.get_by_label(RESUME).click_accesskit();
        host.run();
        assert_eq!(
            host.state().activations,
            [first + 1, second + 1],
            "only second"
        );
        assert!(host.state().modal, "still open");
    }
}

#[test]
fn a_pair_fails_before_painting_if_both_buttons_cannot_be_shown() {
    use protected_surface::Error;

    let id = Id::unique("capture");
    let pause = Button::new(id.with("pause"), PAUSE);
    for (other, expected) in [
        (pause, Error::DuplicateId),
        (
            Button::new(id.with("resume"), RESUME).artwork(egui::vec2(180.0, 40.0)),
            Error::InsufficientSpace,
        ),
    ] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 300.0))
            .build_ui_state(
                |ui, error| {
                    *error =
                        protected_surface::pair(ui, id, [pause, other], |_, _, _| {}, |_| {}).err();
                },
                None,
            );
        host.run();
        assert_eq!(*host.state(), Some(expected), "pair error");
        assert!(host.query_by_label(PAUSE).is_none(), "no partial pair");
    }
}
