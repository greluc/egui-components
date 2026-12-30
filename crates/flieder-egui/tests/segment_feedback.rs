//! Pointer and touch gestures, visual feedback and contrast for every palette.

use egui::{
    Color32, Event, Id, Modifiers, PointerButton, Pos2, Rect, Shape, StrokeKind, TouchDeviceId,
    TouchId, TouchPhase,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::segmented::{self, Kind, Segment};
use flieder_egui::{Density, Motion, appearance};

#[derive(Default)]
struct State {
    selected: u8,
    changes: Vec<u8>,
}

fn filters(mode: Mode) -> Harness<'static, State> {
    Harness::builder()
        .with_size(egui::vec2(440.0, 340.0))
        .build_ui_state(
            move |ui, state: &mut State| {
                let _palette =
                    appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                if let Some(key) = segmented::show(
                    ui,
                    Id::unique("filters"),
                    "Filters",
                    Kind::Text,
                    state.selected,
                    &[
                        Segment::new(0, "All").with_count("64"),
                        Segment::new(1, "New").with_count("21"),
                        Segment::new(2, "Old").with_count("43").disabled(),
                    ],
                ) {
                    state.changes.push(key);
                    state.selected = key;
                }
            },
            State::default(),
        )
}

fn pointer(host: &mut Harness<'_, State>, pos: Pos2, pressed: bool) {
    host.event(Event::PointerMoved(pos));
    host.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    host.step();
}

fn rgb(colour: Color32) -> Rgb {
    assert!(colour.is_opaque(), "{colour:?} must be opaque");
    Rgb::new(colour.r(), colour.g(), colour.b())
}

fn check_label(host: &Harness<'_, State>, name: &str, mode: Mode) -> Rect {
    let rect = host.get_by_label(name).rect();
    let mut actual = None;
    let mut ink = None;
    for shape in &host.output().shapes {
        if let Shape::Rect(frame) = &shape.shape
            && frame.rect.contains(rect.center())
            && frame.fill.is_opaque()
        {
            actual = Some(rgb(frame.fill));
        }
        if let Shape::Text(text) = &shape.shape
            && text.galley.text() == name
        {
            let centre = text.pos + text.galley.rect.center().to_vec2();
            assert!(
                centre.distance(rect.center()) <= 0.01,
                "{mode:?} centre of {name}"
            );
            ink = Some(rgb(text.override_text_color.unwrap_or(text.fallback_color)));
        }
    }
    assert!(
        ink.zip(actual)
            .is_some_and(|(text, surface)| text.contrast(surface) >= mode.text_minimum()),
        "{mode:?} painted ink including count in {name}: {ink:?} on {actual:?}"
    );
    rect
}

#[test]
fn filters_keep_contrast_during_a_press_and_cancel_outside_the_target() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let mut host = filters(mode);
        let normal = check_label(&host, "New (21)", mode);
        let selected = check_label(&host, "All (64)", mode);
        let disabled = check_label(&host, "Old (43)", mode);
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.rect.contains(selected.center()) && frame.fill == appearance::colour(palette.selection)
        )), "local selection fill in {mode:?}");
        assert!(
            host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                Shape::LineSegment {points: [start, end], stroke} if selected.contains(*start)
                    && end.y > selected.center().y && (stroke.width - 3.0).abs() < 0.1
                    && stroke.color == appearance::colour(palette.workspace().marker)
            )),
            "local accent line in {mode:?}"
        );
        assert!(
            host.get_by_label("Old (43)").accesskit_node().is_disabled(),
            "disabled at {mode:?}"
        );
        assert!(
            host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                Shape::LineSegment {points: [start, end], stroke} if disabled.shrink(2.0).contains(*start)
                    && (start.y - end.y).abs() < f32::EPSILON
                    && rgb(stroke.color).contrast(palette.control) >= 3.0
            )),
            "dashed disabled marker in {mode:?}"
        );
        assert!(
            host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                Shape::LineSegment {points: [start, end], stroke}
                    if (start.x - disabled.left()).abs() < f32::EPSILON
                    && (end.y - start.y - disabled.height()).abs() < f32::EPSILON
                    && rgb(stroke.color).contrast(palette.control) >= 3.0
            )),
            "shared separator in {mode:?}"
        );
        host.get_by_label("New (21)").hover();
        host.run();
        check_label(&host, "New (21)", mode);
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.rect.contains(normal.center()) && normal.contains_rect(frame.rect)
                && frame.stroke.width > 0.0 && rgb(frame.stroke.color).contrast(palette.control) >= 3.0
        )), "hover boundary visible in {mode:?}");
        pointer(&mut host, normal.center(), true);
        check_label(&host, "New (21)", mode);
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.rect.contains(normal.center()) && normal.contains_rect(frame.rect)
                && frame.stroke.width >= 2.0
        )), "pressed boundary visible in {mode:?}");
        assert!(host.state().changes.is_empty(), "press defers activation");
        pointer(&mut host, selected.center(), false);
        assert!(host.state().changes.is_empty(), "drag away cancels");
        host.get_by_label("New (21)").click();
        host.run();
        assert_eq!(host.state().changes, [1], "one pointer choice");
        assert_eq!(
            check_label(&host, "New (21)", mode),
            normal,
            "stable selected width"
        );
        host.get_by_label("New (21)").focus();
        host.run();
        assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            Shape::Rect(frame) if frame.stroke_kind == StrokeKind::Outside && frame.rect.contains(normal.center())
                && frame.stroke.width >= 2.0 && rgb(frame.stroke.color).contrast(palette.canvas) >= 3.0
        )), "focus contrast in {mode:?}");
        host.get_by_label("Old (43)").click_accesskit();
        host.run();
        host.get_by_label("All (64)").click_accesskit();
        host.run();
        assert_eq!(
            host.state().changes,
            [1, 0],
            "only available choices activate via accessibility"
        );
    }
}

#[test]
fn a_touch_tap_commits_once() {
    let mut host = filters(Mode::Light);
    let pos = host.get_by_label("New (21)").rect().center();
    for phase in [TouchPhase::Start, TouchPhase::End] {
        host.event(Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        });
        pointer(&mut host, pos, phase == TouchPhase::Start);
    }
    host.event(Event::PointerGone);
    host.run();
    assert_eq!(
        host.state().changes,
        [1],
        "one change for the touch and its primary pointer"
    );
}
