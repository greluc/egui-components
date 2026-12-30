//! Action samples, profiles and shortcut announcements.

use egui::{FontId, Id, Key, Modifiers, Shape, StrokeKind};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{ActionMetrics, Mode, Palette, Profile, Rgb, Theme};
use flieder_egui::segmented::PreviewState;
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance, inputs};

#[test]
fn the_host_owns_the_advertised_shortcut_and_can_use_the_response() {
    let mut host = Harness::builder().build_ui_state(
        |ui, called: &mut bool| {
            let response =
                ui.add(Action::new(Id::unique("capture"), "Aufnehmen").shortcut("Strg+R"));
            assert!(!response.clicked(), "no implicit activation");
            if ui.input_mut(|input| input.consume_key(Modifiers::CTRL, Key::R)) {
                *called = true;
                response.request_focus();
            }
        },
        false,
    );
    assert_eq!(
        host.get_by_label("Aufnehmen")
            .accesskit_node()
            .data()
            .keyboard_shortcut(),
        Some("Strg+R"),
        "localised key"
    );
    host.key_press_modifiers(Modifiers::CTRL, Key::R);
    host.run();
    assert!(
        *host.state() && host.get_by_label("Aufnehmen").is_focused(),
        "host retains shortcut"
    );
}

#[test]
fn action_insets_are_local_to_the_view_and_do_not_resize_tools() {
    let profile = Theme::Sky
        .profile(Density::Comfortable)
        .with_action_metrics(ActionMetrics::new(44, 16, 8));
    let view = ViewTheme::from_profile(profile, Mode::Dark, Motion::Reduced);
    let _host = Harness::new_ui(|ui| {
        view.scope(ui, Id::unique("first"), |ui| {
            let action = Action::primary(Id::unique("add"), "Add item", &view.palette);
            let width = action.width(ui);
            let shown = ui.add(action);
            let tool = ui.add(Action::toolbar(Id::unique("tool"), "Add item"));
            assert_eq!(shown.rect.height(), 44.0, "requested height");
            assert_eq!(tool.rect.height(), 36.0, "unchanged toolbar");
            assert!(
                (shown.rect.width() - width).abs() < 0.01
                    && (width - tool.rect.width() - 16.0).abs() < 0.01,
                "per-role padding"
            );
            ui.style_mut().override_font_id = Some(FontId::proportional(44.0));
            let large = ui.add(Action::new(Id::unique("large"), "Large"));
            assert!(large.rect.height() > 44.0, "large text wins");
        });
        let touch = Profile::new(Rgb::TEAL, Density::Touch)
            .with_action_metrics(ActionMetrics::new(44, 16, 8))
            .with_toolbar_metrics(ActionMetrics::new(30, 8, 2));
        ViewTheme::from_profile(touch, Mode::Light, Motion::Standard).scope(
            ui,
            Id::unique("second"),
            |ui| {
                let action = ui.add(Action::new(Id::unique("text"), "Touch"));
                let tool = ui.add(Action::toolbar(Id::unique("touch"), "Tool"));
                assert!(
                    action.rect.height() >= 48.0 && tool.rect.height() >= 48.0,
                    "touch floor"
                );
            },
        );
    });
}

const SAMPLES: [PreviewState; 5] = [
    PreviewState::Rest,
    PreviewState::Hovered,
    PreviewState::Pressed,
    PreviewState::Focused,
    PreviewState::Disabled,
];

#[test]
fn passive_actions_keep_their_feedback_when_clicked() {
    let mut system = Palette::brand(Mode::DarkContrast);
    system.control = system.canvas;
    system.accent = system.text;
    system.border = Rgb::new(204, 192, 226);
    let palettes = Mode::ALL.into_iter().map(Palette::brand).chain([system]);
    for palette in palettes {
        for motion in [Motion::Reduced, Motion::Standard] {
            let mut host = Harness::builder()
                .with_size(egui::vec2(840.0, 600.0))
                .with_pixels_per_point(1.5)
                .build_ui(|ui| {
                    ViewTheme::new(palette, Density::Comfortable, motion).apply(ui.style_mut());
                    ui.add(Action::new(Id::unique("live"), "Live"));
                    for state in SAMPLES {
                        inputs::preview(ui, state, |ui| {
                            ui.horizontal(|ui| {
                                let id = Id::unique(state);
                                let actions = [
                                    Action::new(id.with(0), "Standard"),
                                    Action::primary(id.with(1), "Primary", &palette),
                                    Action::destructive(id.with(2), "Delete"),
                                    Action::toggle(id.with(3), "On", true),
                                    Action::toggle(id.with(4), "Off", false),
                                ];
                                for action in actions {
                                    let response = ui.add(action);
                                    assert!(
                                        !response.clicked() && !response.has_focus(),
                                        "passive {state:?}"
                                    );
                                }
                            });
                        });
                    }
                });
            host.key_press(Key::Tab);
            host.run();
            assert!(
                host.get_by_label("Live").is_focused(),
                "tab skipped passive actions"
            );
            let shapes = host.output().shapes.clone();
            for label in ["Standard", "Primary", "Delete", "On", "Off"] {
                let targets: Vec<_> = host
                    .get_all_by_label(label)
                    .map(|node| node.rect())
                    .collect();
                assert_eq!(targets.len(), 5, "all samples for {label}");
                for (target, state) in targets.into_iter().zip(SAMPLES) {
                    let ring=shapes.iter().any(|entry|matches!(&entry.shape,Shape::Rect(frame)
                        if frame.stroke_kind==StrokeKind::Outside && frame.stroke.color==appearance::colour(palette.accent)
                        && frame.rect.contains(target.center())));
                    assert_eq!(
                        ring,
                        state == PreviewState::Focused,
                        "{label} {state:?} ring"
                    );
                    let dash = shapes.iter().any(|entry| {
                        matches!(&entry.shape,Shape::LineSegment{points:[point,_],stroke}
                        if target.contains(*point) && point.y<target.center().y && stroke.width>0.0)
                    });
                    assert_eq!(
                        dash,
                        state == PreviewState::Disabled,
                        "{label} {state:?} availability"
                    );
                }
            }
            if let Some(sample) = host.get_all_by_label("Primary").nth(2) {
                sample.click();
            }
            host.run();
            assert!(
                host.get_by_label("Live").is_focused(),
                "real focus remains unchanged"
            );
            assert!(host.output().shapes == shapes, "fixed sample states");
        }
    }
}
