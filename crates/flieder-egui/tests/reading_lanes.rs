//! Horizontal reading within a virtual line viewport.
use egui::accesskit::Role;
use egui::text::CCursor;
use egui::{Id, Key, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::reading::{Line, Lines};

#[test]
fn arrow_moves_the_text_in_the_focused_column() {
    let source = "0123456789".repeat(90);
    let mut host = Harness::builder().build_ui_state(
        |ui, x: &mut f32| {
            Lines::new(Id::unique("log"), 1).show_with(
                ui,
                None,
                |_, _| Some(Line::new("1", &source)),
                |_, _, response| *x = response.rect.left(),
            );
        },
        0.0,
    );
    host.key_press(Key::Tab);
    host.run();
    let start = *host.state();
    host.key_press(Key::ArrowRight);
    host.run();
    assert!(
        *host.state() < start,
        "the line should move to reveal later characters"
    );
}
#[derive(Default)]
struct View {
    lines_built: usize,
    jump: Option<usize>,
    last_row: Option<usize>,
    requested: Option<f32>,
    short: bool,
    forwarded: Vec<Key>,
}

#[test]
fn paired_columns_keep_distinct_positions_through_data_and_size_changes() -> Result<(), &'static str>
{
    let source = format!("Anfang {} Ende", "0123456789".repeat(90));
    let lines = Lines::new(Id::unique("log"), 10_000).paired();
    let mut host = comparison(lines, &source);
    let left = lines.column(&host.ctx, 0).ok_or("left")?;
    let right = lines.column(&host.ctx, 1).ok_or("right")?;
    assert!(
        left.content_width > left.viewport_width * 3.0,
        "long rows wider than the lane"
    );
    assert_ne!(left.id, right.id, "distinct focus targets");
    host.get_by_role_and_label(Role::ScrollView, "Original")
        .focus();
    host.run();
    host.key_press(Key::End);
    host.run();
    let end = lines.column(&host.ctx, 0).ok_or("end")?;
    assert!(
        (end.offset - end.limit()).abs() < 1.0 && end.offset > 0.0,
        "last character reached"
    );
    verify_final_character(&host, &source);
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(
        host.state().forwarded,
        [Key::ArrowRight],
        "outer view receives edge key"
    );
    host.key_press(Key::ArrowLeft);
    host.run();
    let moved = lines.column(&host.ctx, 0).ok_or("moved")?;
    assert!(moved.offset < end.offset, "back one step");
    assert_eq!(
        lines.column(&host.ctx, 1),
        Some(right),
        "second lane untouched"
    );
    host.key_press(Key::Tab);
    host.run();
    let focused = host.get_by_role_and_label(Role::ScrollView, "Änderung");
    assert!(focused.is_focused(), "Tab advances to second column");
    host.state_mut().requested = Some(120.0);
    host.state_mut().jump = Some(9999);
    host.run();
    let jumped = lines.column(&host.ctx, 1).ok_or("jump")?;
    assert!((jumped.offset - 120.0).abs() < 1.0, "target position");
    assert_eq!(jumped.id, right.id, "stable across virtualisation");
    assert_eq!(
        host.state().last_row,
        Some(9999),
        "shared vertical position"
    );
    assert!(
        host.state().lines_built < 60,
        "only visible and overscan rows"
    );
    assert_eq!(
        lines.column(&host.ctx, 0),
        Some(moved),
        "left keeps independent x"
    );
    host.key_press(Key::Home);
    host.run();
    assert!(
        lines
            .column(&host.ctx, 1)
            .is_some_and(|lane| lane.offset.abs() < 1.0),
        "back to first character"
    );
    host.set_size(egui::vec2(1280.0, 800.0));
    host.run();
    let resized = lines.column(&host.ctx, 0).ok_or("resize")?;
    assert!(
        resized.viewport_width > left.viewport_width && resized.offset <= resized.limit(),
        "new viewport clamps x"
    );
    host.state_mut().short = true;
    host.run();
    assert!(
        lines
            .column(&host.ctx, 0)
            .is_some_and(|lane| lane.offset.abs() < 1.0),
        "short replacement resets x"
    );
    let node = host.get_by_role_and_label(Role::ScrollView, "Original");
    assert_eq!(
        node.accesskit_node().data().scroll_x_max(),
        Some(0.0),
        "no further scroll action"
    );
    Ok(())
}

fn comparison(lines: Lines, source: &str) -> Harness<'_, View> {
    Harness::builder()
        .with_max_steps(24)
        .with_size(egui::vec2(640.0, 400.0))
        .build_ui_state(
            move |ui, state: &mut View| {
                let view = state
                    .requested
                    .take()
                    .map_or(lines, |x| lines.horizontal_offset(1, x));
                state.lines_built = 0;
                view.show_named(
                    ui,
                    state.jump.take(),
                    &["Original", "Änderung"],
                    |row, _| {
                        let text = if state.short { "ok" } else { source };
                        state.lines_built += 1;
                        state.last_row = Some(row);
                        Some(Line::new(row.to_string(), text))
                    },
                    |_, _, _| {},
                );
                ui.input(|input| {
                    for key in [
                        Key::ArrowLeft,
                        Key::ArrowRight,
                        Key::ArrowDown,
                        Key::Home,
                        Key::End,
                    ] {
                        if input.key_pressed(key) {
                            state.forwarded.push(key);
                        }
                    }
                });
            },
            View::default(),
        )
}
#[test]
fn untouched_axes_and_editor_keys_belong_to_the_host() {
    let lines = Lines::new(Id::unique("log"), 1);
    let source = "long example ".repeat(120);
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut (String, bool, usize)| {
            let text = if state.1 { "short" } else { &source };
            lines.show_named(
                ui,
                None,
                &["Notes"],
                |_, _| Some(Line::new("0", text)),
                |_, _, _| {},
            );
            ui.input(|input| {
                if input.key_pressed(Key::ArrowDown) || input.key_pressed(Key::ArrowRight) {
                    state.2 += 1;
                }
            });
            let caption = ui.label("Filter");
            ui.text_edit_singleline(&mut state.0)
                .labelled_by(caption.id);
        },
        (String::from("a"), false, 0),
    );
    host.get_by_role_and_label(Role::ScrollView, "Notes")
        .focus();
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    assert_eq!(
        host.state().2,
        1,
        "vertical key available to outer scroll area"
    );
    host.get_by_role_and_label(Role::ScrollView, "Notes")
        .focus();
    host.run();
    host.state_mut().1 = true;
    host.key_press(Key::ArrowRight);
    host.run();
    assert_eq!(
        host.state().2,
        2,
        "new short content cannot absorb horizontal keys"
    );
    host.state_mut().1 = false;
    host.get_by_label("Filter").focus();
    host.run();
    host.key_press(Key::Home);
    host.run();
    host.event(egui::Event::Text("x".into()));
    host.run();
    assert_eq!(host.state().0, "xa", "text editor receives Home");
    assert!(
        lines
            .column(&host.ctx, 0)
            .is_some_and(|column| column.offset.abs() < 1.0),
        "view has not moved"
    );
}

fn verify_final_character(host: &Harness<'_, View>, source: &str) {
    let last = CCursor::end_of_str(source);
    let at_end = host.output().shapes.iter().any(|clip| {
        if let Shape::Text(line) = &clip.shape
            && line.galley.text() == source
        {
            let char_rect = line
                .galley
                .pos_from_cursor(last)
                .translate(line.pos.to_vec2());
            return clip.clip_rect.expand(1.0).contains(char_rect.center());
        }
        false
    });
    assert!(at_end, "the rendered final character is on screen");
}
