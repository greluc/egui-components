//! Logical text selection in a static right-to-left announcement.

use egui::accesskit::Role;
use egui::{
    Color32, CornerRadius, Event, Id, Key, Margin, Modifiers, OutputCommand, PointerButton, Pos2,
    Rect, Shape,
};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::{Action, Notice, NoticeStyle, Severity};

#[path = "support/reading.rs"]
/// Layout fixture for a host with separate font runs.
pub mod reading;

const MESSAGE: &str = "עדכון נכשל";
const SELECTED: Color32 = Color32::BLACK;
const STYLE: NoticeStyle = NoticeStyle {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    padding: Margin::same(8),
    radius: CornerRadius::same(2),
};

fn window(selectable: bool) -> Harness<'static, String> {
    with_message(MESSAGE, selectable)
}

fn with_message(message: &'static str, selectable: bool) -> Harness<'static, String> {
    Harness::builder()
        .with_step_dt(1.0 / 60.0)
        .with_context_setup(reading::split_fonts)
        .build_ui_state(
            move |ui, field| {
                ui.style_mut().interaction.selectable_labels = selectable;
                ui.visuals_mut().selection.stroke.color = SELECTED;
                ui.add(Notice::new(message, Severity::Error, STYLE).with_id(Id::unique("status")));
                ui.add(
                    Notice::new("שלום Queue", Severity::Warning, STYLE)
                        .with_id(Id::unique("queue")),
                );
                ui.add(Action::new(Id::unique("first"), "First"));
                ui.add(Action::new(Id::unique("second"), "Second"));
                let label = ui.label("Title");
                ui.text_edit_singleline(field).labelled_by(label.id);
            },
            String::from("Field"),
        )
}

fn copy(host: &mut Harness<'_, String>, expected: Option<&str>) {
    host.event(Event::Copy);
    host.step();
    let mut copies = host
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|command| {
            if let OutputCommand::CopyText(text) = command {
                Some(text.as_str())
            } else {
                None
            }
        });
    assert_eq!(copies.next(), expected, "logical selection");
    assert_eq!(copies.next(), None, "one owner per copy");
}

fn double_click(host: &mut Harness<'_, String>, position: Pos2) {
    host.event(Event::PointerMoved(position));
    host.step();
    for _ in 0..2 {
        host.drag_at(position);
        host.step();
        host.event(Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        host.step();
    }
}

fn check_ink(host: &Harness<'_, String>, message: &str, selected: impl Fn(char) -> bool) {
    let mut checked = false;
    for shape in &host.output().shapes {
        let Shape::Text(text) = &shape.shape else {
            continue;
        };
        if text.galley.text() != message {
            continue;
        }
        for row in &text.galley.rows {
            for glyph in &row.glyphs {
                if glyph.uv_rect.is_nothing() {
                    continue;
                }
                let expected = if selected(glyph.chr) {
                    SELECTED
                } else {
                    STYLE.foreground
                };
                let actual = usize::try_from(glyph.first_vertex)
                    .ok()
                    .and_then(|index| row.visuals.mesh.vertices.get(index))
                    .map(|vertex| vertex.color);
                assert_eq!(actual, Some(expected), "foreground of {}", glyph.chr);
                checked = true;
            }
        }
    }
    assert!(checked, "painted glyphs of {message}");
}

fn message(host: &Harness<'_, String>) -> Rect {
    let alert = host.get_by_role_and_label(Role::Alert, MESSAGE);
    assert!(
        alert.query_by_role(Role::TextRun).is_none(),
        "visual glyphs stay out of the announcement"
    );
    alert.rect()
}

#[test]
fn the_rightmost_word_copies_in_reading_order_and_yields_to_the_next_tab_stop() {
    let mut host = window(true);
    let bounds = message(&host);
    double_click(
        &mut host,
        bounds.right_center() - egui::vec2(bounds.width() * 0.2, 0.0),
    );
    copy(&mut host, Some("עדכון"));
    host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    host.run();
    copy(&mut host, Some("עדכו"));
    host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    host.run();
    copy(&mut host, Some("עדכון"));
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    copy(&mut host, Some(MESSAGE));
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label("First").is_focused(), "no extra tab stop");
    copy(&mut host, None);
}

#[test]
fn arrow_keys_follow_the_selected_latin_word_and_copy_only_the_active_message() {
    let mut host = window(true);
    let bounds = message(&host);
    double_click(
        &mut host,
        bounds.right_center() - egui::vec2(bounds.width() * 0.2, 0.0),
    );
    copy(&mut host, Some("עדכון"));
    host.run_steps(20);
    let other = host.get_by_role(Role::Status).rect();
    double_click(
        &mut host,
        other.left_center() + egui::vec2(other.width() * 0.2, 0.0),
    );
    copy(&mut host, Some("Queue"));
    check_ink(&host, "שלום Queue", |ch| ch.is_ascii_alphabetic());
    host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    host.run();
    copy(&mut host, Some("Queu"));
    host.key_press(Key::Escape);
    host.run();
    copy(&mut host, None);
}

#[test]
fn shift_arrows_cross_the_language_boundary_in_both_directions() {
    let mut host = window(true);
    let bounds = host.get_by_role(Role::Status).rect();
    double_click(
        &mut host,
        bounds.left_center() + egui::vec2(bounds.width() * 0.2, 0.0),
    );
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    copy(&mut host, Some("שלום Queue"));
    for expected in [
        "שלום Queu",
        "שלום Que",
        "שלום Qu",
        "שלום Q",
        "שלום ",
        "שלום",
        "שלו",
    ] {
        host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        host.run();
        copy(&mut host, Some(expected));
    }
    for expected in ["שלום", "שלום ", "שלום Q"] {
        host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        host.run();
        copy(&mut host, Some(expected));
    }
}

#[test]
fn a_double_click_inside_an_isolate_selects_only_the_visible_word() -> Result<(), &'static str> {
    let source = "שרת \u{2068}host-02.example\u{2069} פעיל";
    for (target, expected) in [('x', "example"), ('h', "host")] {
        let mut host = with_message(source, true);
        let point = host
            .output()
            .shapes
            .iter()
            .find_map(|part| {
                let Shape::Text(text) = &part.shape else {
                    return None;
                };
                if text.galley.text() != source {
                    return None;
                }
                text.galley.rows.iter().find_map(|row| {
                    let letter = row.glyphs.iter().find(|glyph| glyph.chr == target)?;
                    let start = text.pos
                        + row.pos.to_vec2()
                        + letter.logical_rect().left_center().to_vec2();
                    Some(start + egui::vec2(letter.advance_width * 0.25, 0.0))
                })
            })
            .ok_or("missing host name letter")?;
        double_click(&mut host, point);
        copy(&mut host, Some(expected));
    }
    Ok(())
}

#[test]
fn a_drag_selects_graphemes_only_when_labels_are_selectable() {
    for selectable in [false, true] {
        let mut host = window(selectable);
        for button in ["First", "Second"] {
            host.key_press(Key::Tab);
            host.run();
            host.key_press(Key::Enter);
            host.run();
            assert!(host.get_by_label(button).is_focused(), "focus on {button}");
        }
        let bounds = message(&host);
        let start = bounds.left_center() + egui::vec2(0.5, 0.0);
        let end = bounds.left_center() + egui::vec2(bounds.width() * 0.4, 0.0);
        drag(&mut host, start, end);
        copy(&mut host, selectable.then_some("נכשל"));
    }
}

fn drag(host: &mut Harness<'_, String>, start: Pos2, end: Pos2) {
    host.event(Event::PointerMoved(start));
    host.step();
    host.drag_at(start);
    host.step();
    host.event(Event::PointerMoved(end));
    host.step();
    host.drop_at(end);
    host.run();
}

#[test]
fn a_selection_across_rows_keeps_the_logical_line_break_and_marks() {
    let source = "הודעה\nכָּבוּ";
    let mut host = with_message(source, true);
    let bounds = host.get_by_role_and_label(Role::Alert, source).rect();
    let inset = egui::vec2(0.5, -0.5);
    drag(
        &mut host,
        bounds.right_top() - inset,
        bounds.left_bottom() + inset,
    );
    copy(&mut host, Some(source));
    check_ink(&host, source, |_| true);
    host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
    host.run();
    copy(&mut host, Some("הודעה\nכָּב"));
    host.get_by_role(Role::TextInput).focus();
    host.run();
    host.key_press_modifiers(Modifiers::COMMAND, Key::A);
    host.run();
    copy(&mut host, Some("Field"));
}
