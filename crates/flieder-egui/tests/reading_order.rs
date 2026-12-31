//! Check visual word positions independently of logical names.

use egui::accesskit::{Role, TextDirection};
use egui::{Color32, CornerRadius, Galley, Id, Key, Margin, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::{Action, Notice, NoticeStyle, Severity, reading as text};

#[path = "support/reading.rs"]
/// Layout fixture for a host with separate font runs.
pub mod reading;

const STYLE: NoticeStyle = NoticeStyle {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    padding: Margin::same(8),
    radius: CornerRadius::same(2),
};

fn painted<'a>(host: &'a Harness<'_, bool>, text: &str) -> Result<&'a Galley, &'static str> {
    let found = host.output().shapes.iter().find_map(|part| {
        if let Shape::Text(shape) = &part.shape
            && shape.galley.text() == text
        {
            Some(shape.galley.as_ref())
        } else {
            None
        }
    });
    found.ok_or("missing logical source")
}

fn check_order(galley: &Galley, first: char, last: char) {
    let position = |letter| {
        galley
            .rows
            .iter()
            .flat_map(|row| &row.glyphs)
            .find(|glyph| glyph.chr == letter)
            .map(|glyph| glyph.pos.x)
    };
    let pair = position(first).zip(position(last));
    assert!(
        pair.is_some_and(|(start, end)| start > end),
        "first word on the right for {:?}, got {first} and {last} at {pair:?}",
        galley.text(),
    );
}

#[test]
fn messages_and_commands_keep_their_reading_order() -> Result<(), &'static str> {
    for (message, first, last) in [
        ("لم يتم الحفظ", 'م', 'ظ'),
        ("بازی متوقف شد", 'ب', 'ش'),
        ("עדכון נכשל", 'ע', 'ל'),
    ] {
        let command = "נסה שוב";
        let mut host = Harness::builder()
            .with_context_setup(reading::split_fonts)
            .build_ui_state(
                |ui, clicked| {
                    ui.add(Notice::new(message, Severity::Error, STYLE));
                    *clicked |= ui.add(Action::new(Id::unique("retry"), command)).clicked();
                },
                false,
            );
        host.get_by_role_and_label(Role::Alert, message);
        host.key_press(Key::Tab);
        host.run();
        assert!(
            host.get_by_role_and_label(Role::Button, command)
                .is_focused(),
            "command focus"
        );
        check_order(painted(&host, message)?, first, last);
        check_order(painted(&host, command)?, 'נ', 'ב');
        host.key_press(Key::Enter);
        host.run();
        assert!(*host.state(), "activate the command");
    }
    Ok(())
}

#[test]
fn mixed_runs_keep_serials_parentheses_and_announcement_direction() -> Result<(), &'static str> {
    let message = "עדכון Server-1.0 (42) נכשל.";
    let caption = "إرسال (12)";
    let name = "إرسال الطلب";
    let host = Harness::builder()
        .with_context_setup(reading::split_fonts)
        .build_ui_state(
            |ui, _| {
                ui.add(Notice::new(message, Severity::Warning, STYLE));
                ui.add_enabled(
                    false,
                    Action::toggle(Id::unique("send"), caption, true).accessible_name(name),
                );
            },
            false,
        );
    let status = host.get_by_role_and_label(Role::Status, message);
    assert_eq!(
        status.accesskit_node().text_direction(),
        Some(TextDirection::RightToLeft),
        "announcement direction"
    );
    let button = host.get_by_role_and_label(Role::Button, name);
    assert!(button.accesskit_node().is_disabled(), "disabled command");
    assert_eq!(
        button.accesskit_node().text_direction(),
        Some(TextDirection::RightToLeft),
        "command direction"
    );
    let row = painted(&host, message)?
        .rows
        .first()
        .ok_or("missing status")?;
    let ink: String = row
        .glyphs
        .iter()
        .filter(|glyph| glyph.advance_width > 0.0)
        .map(|glyph| glyph.chr)
        .collect();
    assert!(
        ink.starts_with('.') && ink.contains("Server-1.0 (42)"),
        "mixed order {ink}"
    );
    check_order(painted(&host, message)?, 'ע', 'ל');
    let button_row = painted(&host, caption)?
        .rows
        .first()
        .ok_or("missing command")?;
    assert!(
        button_row.text().starts_with("(12)"),
        "mirrored brackets with a numeric run"
    );
    Ok(())
}

#[test]
fn wrap_logical_words_before_ordering_each_row() -> Result<(), &'static str> {
    let message = "שלום עולם בדיקה נוספת שניה שלישית רביעית\n\nסוף";
    let command = "اختبار الترتيب عبر سطرين طويلين";
    for scale in [1.0, 1.5, 2.0] {
        let host = Harness::builder()
            .with_context_setup(reading::split_fonts)
            .with_pixels_per_point(scale)
            .with_size(egui::vec2(144.0, 570.0))
            .build_ui_state(
                |ui, _| {
                    ui.add(Notice::new(message, Severity::Error, STYLE));
                    ui.add(Action::link(Id::unique("link"), command));
                },
                false,
            );
        for (text, role) in [(message, Role::Alert), (command, Role::Link)] {
            let bounds = host.get_by_role_and_label(role, text).rect();
            let galley = painted(&host, text)?;
            assert!(bounds.right() <= 144.0, "fit {bounds:?} at {scale}");
            assert!(galley.rows.len() > 1, "wrap {text} at {scale}");
            assert_eq!(
                galley
                    .rows
                    .iter()
                    .filter(|row| row.ends_with_newline)
                    .count(),
                text.matches('\n').count(),
                "preserve explicit breaks"
            );
            assert!(
                galley
                    .rows
                    .iter()
                    .all(|row| row.rect().right() <= bounds.width() + 1.0),
                "keep the row in {bounds:?}"
            );
        }
        let status = painted(&host, message)?;
        let first = status.rows.first().ok_or("first line")?;
        assert!(
            first.text().contains('ש') && !first.text().contains('ף'),
            "first logical line"
        );
        assert!(
            status
                .rows
                .last()
                .is_some_and(|row| row.text().contains('ף')),
            "last logical line"
        );
    }
    Ok(())
}

#[test]
fn isolated_identifiers_keep_their_order_across_font_runs() -> Result<(), &'static str> {
    let source = "בדיקה \u{2068}host-02.example\u{2069} נכשלה";
    let host = Harness::builder()
        .with_context_setup(reading::split_fonts)
        .build_ui_state(
            |ui, _| {
                ui.add(Notice::new(source, Severity::Error, STYLE));
            },
            false,
        );
    host.get_by_role_and_label(Role::Alert, source);
    let status = painted(&host, source)?;
    let row = status.rows.first().ok_or("missing identifier")?;
    assert!(
        row.text().contains("host-02.example"),
        "keep the identifier intact"
    );
    check_order(status, 'ב', 'נ');
    Ok(())
}

#[test]
fn a_long_word_can_break_only_between_graphemes() -> Result<(), &'static str> {
    let text = "בָּ".repeat(34);
    let host = Harness::builder()
        .with_context_setup(reading::split_fonts)
        .with_size(egui::vec2(102.0, 400.0))
        .build_ui_state(
            |ui, _| {
                ui.add(Notice::new(&text, Severity::Warning, STYLE));
            },
            false,
        );
    let status = painted(&host, &text)?;
    assert!(status.rows.len() > 1, "break the overlong word");
    for row in &status.rows {
        assert!(row.size.x <= 86.0, "line fits the notice padding");
        assert!(
            row.glyphs.first().is_some_and(|glyph| glyph.chr == 'ב'),
            "begin each line on a base character"
        );
    }
    Ok(())
}

#[test]
fn standalone_titles_and_labels_share_the_notice_reading_order() -> Result<(), &'static str> {
    let title = "حالة الجهاز";
    let caption = "בדיקה הצליחה";
    let host = Harness::builder()
        .with_context_setup(reading::split_fonts)
        .build_ui_state(
            |ui, _| {
                text::heading(ui, title);
                text::label(ui, egui::RichText::new(caption).strong());
            },
            false,
        );
    host.get_by_role_and_label(Role::Heading, title);
    host.get_by_value(caption);
    check_order(painted(&host, title)?, 'ح', 'ز');
    check_order(painted(&host, caption)?, 'ב', 'צ');
    Ok(())
}
