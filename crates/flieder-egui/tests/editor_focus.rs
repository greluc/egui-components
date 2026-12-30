//! Native input focus in nested scroll views and modal forms.

use egui::accesskit::Role;
use egui::{Event, FontId, Frame, Id, Key, Modifiers, Rect, Response, ScrollArea, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::dialog::{self, Choice, Outcome};
use flieder_egui::inputs::{Edit, EditEvent, Number};
use flieder_egui::{Action, ViewTheme};

#[derive(Default)]
struct ScrollForm {
    name: String,
    length: String,
    focus: Option<Rect>,
    viewport: Option<Rect>,
}

impl ScrollForm {
    fn record(&mut self, response: &Response) {
        if response.has_focus() {
            self.focus = Some(ViewTheme::focus_rect(response));
        }
    }

    fn fields(&mut self, ui: &mut Ui) {
        ui.add_space(300.0);
        let text = Edit::new(Id::unique("name"), "Name")
            .error(Some("Required"))
            .show_editor(ui, &mut self.name, "");
        self.record(&text.response);
        ui.add_space(300.0);
        let number = Number::unbounded(Id::unique("length"), "Length")
            .unit("mm")
            .error(Some("Invalid"))
            .show_response(
                ui,
                &mut self.length,
                None,
                |s| s.parse().ok(),
                |n| n.to_string(),
            );
        self.record(&number.response);
        ui.add_space(300.0);
    }
}

fn scroll_view(ui: &mut Ui, form: &mut ScrollForm) {
    ui.style_mut().override_font_id = Some(FontId::proportional(2.25 * 16.0));
    form.focus = None;
    let outer = ScrollArea::vertical()
        .id_salt("outer")
        .animated(false)
        .show(ui, |ui| {
            ui.add_space(16.0);
            let inner = ScrollArea::vertical()
                .id_salt("fields")
                .max_height(240.0)
                .animated(false)
                .show(ui, |ui| {
                    Frame::new()
                        .inner_margin(8.0)
                        .show(ui, |ui| form.fields(ui));
                });
            ui.add_space(300.0);
            inner.inner_rect
        });
    form.viewport = Some(outer.inner_rect.intersect(outer.inner));
}

#[test]
fn nested_scroll_reaches_text_number_and_corrections() -> Result<(), &'static str> {
    let mut host = Harness::builder()
        .with_size(egui::vec2(480.0, 360.0))
        .with_pixels_per_point(1.5)
        .build_ui_state(scroll_view, ScrollForm::default());
    for (modifiers, label, message) in [
        (Modifiers::NONE, "Name", "Required"),
        (Modifiers::NONE, "Length", "Invalid"),
        (Modifiers::SHIFT, "Name", "Required"),
    ] {
        host.key_press_modifiers(modifiers, Key::Tab);
        host.run();
        let response = host.get_by_role_and_label(Role::TextInput, label);
        let correction = host.get_by_role_and_label(Role::Label, message).rect();
        let ring = host.state().focus.ok_or("no focused response")?;
        let visible = host.state().viewport.ok_or("no scroll viewport")?;
        assert!(response.is_focused(), "native focus {label}");
        assert!(ring.contains_rect(response.rect()), "ring outside field");
        assert!(visible.contains_rect(ring), "ring {ring:?} in {visible:?}");
        assert!(
            visible.contains_rect(correction),
            "correction {correction:?} in {visible:?}"
        );
    }
    Ok(())
}

#[test]
fn opening_and_cancelling_keep_the_public_target() {
    let name = Edit::new(Id::unique("name"), "Name").char_limit(8);
    let mut host = Harness::new_ui_state(
        move |ui, state: &mut (bool, String, Option<EditEvent>)| {
            let opener = ui.add(Action::new(Id::unique("open"), "Open"));
            state.0 |= opener.clicked();
            let palette = Palette::brand(Mode::Dark);
            let options = [
                Choice::primary(0, "Save", &palette),
                Choice::cancel(1, "Cancel"),
            ];
            let decision = dialog::form(ui, &opener, state.0, "Edit", &options, |ui| {
                if let Some(event) = name.show_editor(ui, &mut state.1, "AB").decision.event {
                    state.2 = Some(event);
                }
                true
            });
            state.0 &= decision == Outcome::Pending;
        },
        (false, "AB".into(), None),
    );
    host.get_by_label("Open").click();
    host.run();
    assert!(name.target().has_focus(&host.ctx), "dialog opens in field");
    host.event(Event::Text("x".into()));
    host.run();
    host.key_press(Key::Escape);
    host.run();
    assert!(host.state().0, "first Escape cancels the draft");
    assert_eq!(host.state().1, "AB", "saved value restored");
    assert_eq!(host.state().2, Some(EditEvent::Revert), "caller informed");
    assert!(name.target().has_focus(&host.ctx), "focus retained");
    host.event(Event::Text("y".into()));
    host.run();
    assert!(host.state().1.contains('y'), "immediate re-entry");
}

#[test]
fn a_correction_appearing_after_focus_reveals_the_shortcut_and_message() {
    use flieder_egui::inputs::ShortcutField;

    const ERROR: &str = "Diese Tastenkombination wird bereits verwendet.";
    let mut host = Harness::builder()
        .with_size(egui::vec2(800.0, 600.0))
        .build_ui_state(
            |ui, state: &mut (bool, Rect, Rect)| {
                let scroll = ScrollArea::vertical()
                    .max_height(240.0)
                    .animated(false)
                    .show(ui, |ui| {
                        ui.add_space(440.0);
                        let button =
                            ShortcutField::new(Id::unique("build"), "Bauen", "Aufzeichnen")
                                .side_label()
                                .with_error(state.0.then_some(ERROR))
                                .show_response(ui, "Ctrl+B", Ok::<_, ()>);
                        state.1 = ViewTheme::focus_rect(&button.response);
                        ui.add_space(200.0);
                    });
                state.2 = scroll.inner_rect;
            },
            (false, Rect::NOTHING, Rect::NOTHING),
        );
    host.key_press(Key::Tab);
    host.run();
    host.state_mut().0 = true;
    host.run();
    let warning = host.get_by_role_and_label(Role::Label, ERROR).rect();
    let (_, ring, viewport) = *host.state();
    assert!(
        viewport.contains_rect(ring),
        "ring {ring:?} in {viewport:?}"
    );
    assert!(
        viewport.contains_rect(warning),
        "warning {warning:?} in {viewport:?}"
    );
}

#[test]
fn a_missing_immutable_measurement_has_no_numeric_value()
-> Result<(), flieder_egui::inputs::InvalidScale> {
    let field = Number::try_stepped(Id::unique("missing"), "Radius", 0.1)?;
    let host = Harness::builder().build_ui(|ui| {
        field
            .unit("mm")
            .placeholder("Mixed")
            .read_only(ui, None, |value| value.to_string());
    });
    let field = host.get_by_role_and_label(Role::SpinButton, "Radius");
    let node = field.accesskit_node().data();
    assert!(node.is_read_only(), "cannot edit missing measurement");
    assert_eq!(node.numeric_value(), None, "absence is not zero");
    assert_eq!(node.value(), Some("Mixed"), "host's placeholder");
    Ok(())
}

#[test]
fn an_oversized_correction_can_scroll_past_the_focused_editor() {
    struct Form {
        scroll: Option<f32>,
        viewport: Rect,
        outline: Rect,
        end: f32,
        bottom: f32,
    }

    let message = "Korrigieren Sie die Eingabe. ".repeat(80);
    let mut host = Harness::builder()
        .with_size(egui::vec2(480.0, 360.0))
        .build_ui_state(
            |ui, form: &mut Form| {
                let mut area = ScrollArea::vertical().max_height(150.0).animated(false);
                if let Some(offset) = form.scroll.take() {
                    area = area.vertical_scroll_offset(offset);
                }
                let scroll = area.show(ui, |ui| {
                    ui.add_space(300.0);
                    let response = Frame::new()
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            Edit::new(Id::unique("name"), "Name")
                                .error(Some(&message))
                                .read_only(ui, "Siding")
                        })
                        .inner;
                    form.outline = ViewTheme::focus_rect(&response);
                    form.end = ui.min_rect().bottom();
                });
                form.viewport = scroll.inner_rect;
                form.bottom = scroll.content_size.y - scroll.inner_rect.height();
            },
            Form {
                scroll: None,
                viewport: Rect::NOTHING,
                outline: Rect::NOTHING,
                end: 0.0,
                bottom: 0.0,
            },
        );
    host.key_press(Key::Tab);
    host.run();
    let form = host.state();
    assert!(
        form.viewport.contains_rect(form.outline),
        "ring {:?} in {:?} before scrolling",
        form.outline,
        form.viewport
    );
    assert!(
        form.end > form.viewport.bottom(),
        "correction exceeds the viewport"
    );
    host.state_mut().scroll = Some(form.bottom);
    host.run();
    let form = host.state();
    assert!(
        (form.end - form.viewport.bottom()).abs() < 1.0,
        "last line remains reachable"
    );
    assert!(
        form.outline.bottom() < form.viewport.top(),
        "no automatic jump back"
    );
}
