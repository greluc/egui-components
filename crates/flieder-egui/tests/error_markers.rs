//! Check correction symbols and their accessible names in a personal palette.

use egui::accesskit::{Live, Role};
use egui::{Color32, Id, Shape, TextEdit, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::feedback::{Badge, Phase, ResultState, Strip, Summary, Surface, Tone};
use flieder_egui::system::{ColourPair, ForcedColours, Settings};
use flieder_egui::{Density, Field, Motion, Notice, Severity, ViewTheme, appearance};

const CORAL: Color32 = Color32::from_rgb(0xff, 0x8c, 0x80);
const CORRECTION: &str = "Choose a name that is not already in use.";
const ALERT: &str = "The change could not be saved. Check the name.";

fn view() -> ViewTheme {
    ViewTheme::new(
        Palette::new(Mode::LightContrast, Rgb::SKY),
        Density::Compact,
        Motion::Reduced,
    )
}

fn messages(ui: &mut Ui, palette: &Palette) {
    let mut name = String::new();
    let input = TextEdit::singleline(&mut name).desired_width(f32::INFINITY);
    ui.add(Field::new(Id::unique("name"), "Name", input).with_error(Some(CORRECTION)));
    let severity = Severity::Error;
    ui.add(Notice::new(
        ALERT,
        severity,
        appearance::notice(palette, severity),
    ));
}

#[test]
fn corrections_and_alerts_pair_each_wrapping_message_with_one_silent_cross() {
    for scale in [1.0, 1.5, 2.0] {
        let host = Harness::builder()
            .with_size(egui::vec2(188.0, 440.0))
            .with_pixels_per_point(scale)
            .build_ui(|ui| {
                let theme = view();
                theme.scope(ui, Id::unique("view"), |ui| messages(ui, &theme.palette));
            });
        let input = host.get_by_role_and_label(Role::TextInput, "Name");
        let text = host.get_by_label(CORRECTION);
        assert_eq!(
            input.accesskit_node().data().error_message(),
            Some(text.accesskit_node().locate().0),
            "field links to its correction"
        );
        assert_eq!(text.accesskit_node().live(), Live::Polite, "correction");
        let alert = host.get_by_role_and_label(Role::Alert, ALERT);
        assert_eq!(alert.accesskit_node().live(), Live::Assertive, "failure");
        let shapes = &host.output().shapes;
        let discs = shapes.iter().filter_map(|clip| {
            let Shape::Circle(circle) = &clip.shape else {
                return None;
            };
            (circle.fill == Color32::BLACK).then_some(circle)
        });
        assert_eq!(discs.clone().count(), 2, "one disc per message at {scale}");
        for (disc, label) in discs.zip([text.rect(), alert.rect()]) {
            assert!(disc.center.x + disc.radius < label.left(), "clear of text");
            assert!(label.height() > 2.0 * disc.radius, "wrapped text");
            let lines = shapes.iter().filter(|clip| {
                matches!(&clip.shape, Shape::LineSegment {points, stroke}
                    if stroke.color == CORAL && points.iter().all(|p| p.distance(disc.center) < disc.radius))
            });
            assert_eq!(lines.count(), 2, "cross on each disc");
        }
    }
}

#[test]
fn the_passive_error_badge_measures_the_cross_and_keeps_its_full_name() {
    for scale in [1.0, 1.5, 2.0] {
        let mut host = Harness::builder()
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, measured| {
                    view().apply(ui.style_mut());
                    let badge = Badge::new("Error", Tone::Error);
                    *measured = badge.width(ui);
                    badge.show(ui, *measured);
                    Badge::new(CORRECTION, Tone::Error).show(ui, 85.0);
                    ui.button("Review").on_hover_text("Check the name");
                },
                0.0,
            );
        host.key_press(egui::Key::Tab);
        host.run();
        assert!(
            host.get_by_label("Review").is_focused(),
            "badges are passive"
        );
        let labels = [host.get_by_label("Error"), host.get_by_label(CORRECTION)];
        let shapes = &host.output().shapes;
        for (label, limit) in labels.into_iter().zip([*host.state(), 85.0]) {
            let frame = shapes.iter().find_map(|clip| {
                let Shape::Rect(frame) = &clip.shape else {
                    return None;
                };
                (frame.fill == Color32::BLACK && frame.rect.contains_rect(label.rect()))
                    .then_some(frame)
            });
            assert!(
                frame.is_some_and(|r| r.rect.width() <= limit + 1.0 / scale),
                "label fits its black backing at {scale} within {limit}"
            );
            assert!(
                shapes.iter().any(|clip| matches!(&clip.shape,
                Shape::Circle(c) if c.stroke.color == CORAL && c.center.x < label.rect().left()
                    && label.rect().y_range().contains(c.center.y))),
                "circled cross beside text"
            );
        }
        assert!(
            shapes
                .iter()
                .any(|clip| matches!(&clip.shape, Shape::Text(t)
            if t.galley.text() == "Error" && !t.galley.elided
                && t.galley.job.sections.iter().any(|s| s.format.color == CORAL))),
            "full coral label at its measured width"
        );
    }
}

#[test]
fn feedback_marks_failures_once_and_respects_the_host_symbol() {
    let host =
        Harness::builder()
            .with_size(egui::vec2(270.0, 650.0))
            .build_ui(|ui| {
                view().scope(ui, Id::unique("feedback"), |ui| {
                    Strip::new("Folder", "Selected", CORRECTION).show(ui);
                    let _action = Surface::new(
                        Id::unique("empty"),
                        Phase::Failed,
                        "Unavailable",
                        "Try again",
                    )
                    .show(ui);
                    let _action = Surface::new(
                        Id::unique("other"),
                        Phase::Failed,
                        "Offline",
                        "Check the connection",
                    )
                    .symbol("!")
                    .show(ui);
                    let _event =
                        Summary::new(Id::unique("report"), ResultState::Failed, "Import failed")
                            .show(ui, &[], None, |_| {});
                });
            });
    let count = host
        .output()
        .shapes
        .iter()
        .filter(|s| matches!(&s.shape, Shape::Circle(c) if c.fill == Color32::BLACK))
        .count();
    assert_eq!(
        count, 3,
        "strip, placeholder and summary, excluding the host symbol"
    );
    for title in ["Unavailable", "Offline", "Import failed"] {
        assert!(
            host.query_by_role_and_label(Role::Heading, title).is_some(),
            "heading for {title}"
        );
    }
    assert!(
        host.query_by_label(CORRECTION).is_some(),
        "full strip message"
    );
}

#[test]
fn a_badge_at_the_trailing_edge_fits_its_measured_width() {
    for mode in Mode::ALL {
        for scale in [1.0, 1.5, 2.0] {
            let host = Harness::builder()
                .with_pixels_per_point(scale)
                .build_ui(|ui| {
                    let mut theme = view();
                    theme.palette = Palette::new(mode, Rgb::VIOLET);
                    theme.scope(ui, Id::unique("header"), |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("Projekt speichern");
                            let badge = Badge::new("Fehler", Tone::Error);
                            let width = badge.width(ui);
                            ui.add_space((ui.available_width() - width).max(0.0));
                            badge.show(ui, width);
                        });
                    });
                });
            assert!(host.output().shapes.iter().any(|entry| matches!(&entry.shape,
                Shape::Text(t) if t.galley.text() == "Fehler" && !t.galley.elided
                && entry.clip_rect.contains_rect(egui::Rect::from_min_size(t.pos, t.galley.size())))),
                "whole status at the trailing edge in {mode:?} at {scale}");
        }
    }
}

#[test]
fn brand_overrides_and_system_colours_do_not_acquire_coral_marks() {
    let pair = ColourPair::new(Rgb::WHITE, Rgb::BLACK);
    let system = Settings::default().with_forced_colours(ForcedColours {
        window: pair,
        button: pair,
        highlight: ColourPair::new(Rgb::BLACK, Rgb::WHITE),
        hotlight: Rgb::VIOLET,
    });
    let mut custom = view();
    custom.palette.error = Rgb::new(0x60, 0x10, 0x20);
    let mut views = vec![system.resolve(view()), custom];
    for mode in Mode::ALL {
        views.push(ViewTheme::new(
            Palette::brand(mode),
            Density::Compact,
            Motion::Reduced,
        ));
        if mode != Mode::LightContrast {
            views.push(ViewTheme::new(
                Palette::new(mode, Rgb::ORANGE),
                Density::Touch,
                Motion::Reduced,
            ));
        }
    }
    for theme in views {
        let host = Harness::new_ui(|ui| {
            theme.scope(ui, Id::unique("feedback"), |ui| {
                messages(ui, &theme.palette);
                Badge::new("Failed", Tone::Error).show(ui, 120.0);
            });
        });
        assert!(
            !host
                .output()
                .shapes
                .iter()
                .any(|entry| matches!(&entry.shape,
            Shape::LineSegment {stroke, ..} if stroke.color == CORAL)),
            "no coral cross in {theme:?}"
        );
    }
}
