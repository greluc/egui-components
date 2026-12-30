//! Native input focus in nested scroll views and modal forms.

use egui::accesskit::Role;
use egui::{Event, FontId, Frame, Id, Key, Modifiers, Rect, Response, ScrollArea, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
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
    fn reveal(&mut self, ui: &Ui, response: &Response) {
        if response.has_focus() {
            let ring = ViewTheme::focus_rect(response);
            self.focus = Some(ring);
            let mut target = ring;
            target.max.y = target.max.y.max(ui.min_rect().bottom());
            ui.scroll_to_rect(target, None);
        }
    }

    fn fields(&mut self, ui: &mut Ui) {
        ui.add_space(300.0);
        let text = Edit::new(Id::unique("name"), "Name")
            .error(Some("Required"))
            .show_editor(ui, &mut self.name, "");
        self.reveal(ui, &text.response);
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
        self.reveal(ui, &number.response);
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
