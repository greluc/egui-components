//! A menu can disappear while a form retains its own identity.
use egui::accesskit::Toggled;
use egui::{Event, Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette};
use flieder_egui::dialog::{self, Choice, FormAnchor, Outcome};
use flieder_egui::inputs::{Edit, EditEvent, Setting};

#[derive(Default)]
struct Host {
    open: bool,
    draft: String,
    saved: String,
    checked: bool,
}

#[test]
fn shortcut_form_restores_previous_focus_and_accepts_a_pending_edit() {
    for long in [true, false] {
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 300.0))
            .build_ui_state(
                move |ui, state: &mut Host| {
                    let previous = ui.button("Document");
                    if ui.input(|input| input.key_pressed(Key::F8)) {
                        state.open = true;
                    }
                    let palette = Palette::brand(Mode::Light);
                    let choices = [
                        Choice::primary(0, "Save", &palette),
                        Choice::cancel(1, "Cancel"),
                    ];
                    let anchor = FormAnchor::new(Id::unique("properties"), previous.id);
                    let result =
                        dialog::form_at(ui, anchor, state.open, "Properties", &choices, |ui| {
                            if Edit::new(Id::unique("title"), "Title").show(
                                ui,
                                &mut state.draft,
                                &state.saved,
                            ) == Some(EditEvent::Commit)
                            {
                                state.saved.clone_from(&state.draft);
                            }
                            if let Some(next) = Setting::new(Id::unique("grid"), "Grid")
                                .check(ui, Toggled::from(state.checked))
                            {
                                state.checked = next;
                            }
                            if long {
                                ui.add_space(700.0);
                            }
                            true
                        });
                    if result != Outcome::Pending {
                        state.open = false;
                    }
                },
                Host::default(),
            );
        host.key_press(Key::Tab);
        host.run();
        host.key_press(Key::F8);
        host.run();
        host.event(Event::Text("Draft".into()));
        host.run();
        host.get_by_label("Grid").click_accesskit();
        host.run();
        assert!(host.state().checked, "assistive change");
        assert_eq!(host.state().saved, "Draft", "previous edit accepted");
        host.key_press(Key::Escape);
        host.run();
        assert!(host.get_by_label("Document").is_focused(), "return focus");
    }
}
