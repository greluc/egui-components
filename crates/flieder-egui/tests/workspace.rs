//! Reserved commands, short readouts and a separately scrollable task.

use egui::{Id, Key, Shape, Ui, UiBuilder};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Capabilities, DensityPreference, Mode, Palette};
use flieder_egui::{Action, Density, Motion, ViewTheme, dialog, responsive};

#[derive(Default)]
struct State {
    presses: usize,
    clicks: usize,
    modal: bool,
    end: bool,
}

fn workspace(ui: &mut Ui, state: &mut State) {
    let screen = ui.ctx().content_rect();
    let ui = &mut ui.new_child(UiBuilder::new().max_rect(screen));
    ui.set_clip_rect(screen);
    let density = DensityPreference::Automatic.resolve(Capabilities::Hybrid, Density::Compact);
    let view = ViewTheme::new(Palette::default(), density, Motion::Reduced);
    view.apply(ui.style_mut());
    let id = Id::unique("workspace");
    let (presses, clicks) = responsive::workspace(
        ui,
        id,
        204.0,
        &["Connected", "Saved locally"],
        |ui| {
            ui.add(Action::new(id.with("menu"), "Menu"));
            let presses = Action::new(id.with("capture"), "Capture").on_press(ui);
            let clicks = ui.add(Action::new(id.with("power"), "Switch")).clicked();
            (presses, usize::from(clicks))
        },
        |ui| {
            let open = ui.add(Action::new(id.with("dialog"), "Open"));
            state.modal |= open.clicked();
            state.modal = dialog::preview(ui, &open, state.modal, "Details", "Dismiss", |ui| {
                ui.label("Contents");
            });
            ui.add_space(900.0);
            let last = ui.add(Action::new(id.with("last"), "Last"));
            if state.end {
                last.scroll_to_me(None);
                state.end = false;
            }
        },
    );
    state.presses += presses;
    state.clicks += clicks;
}

#[test]
fn pinned_area_is_usable_while_work_scrolls_and_above_a_modal() {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0)
        .build_ui_state(workspace, State::default());
    host.run();
    let bounds = |name| host.get_by_label(name).rect();
    let menu = bounds("Menu");
    let capture = bounds("Capture");
    let switch = bounds("Switch");
    assert!(
        switch.bottom() <= 204.0
            && menu.height() >= 48.0
            && capture.height() >= 48.0
            && switch.height() >= 48.0,
        "reserved targets {menu:?} {capture:?} {switch:?}"
    );
    assert!(
        capture.top() - menu.bottom() >= 12.0 && switch.top() - capture.bottom() >= 12.0,
        "separate actions"
    );
    for name in ["Connected", "Saved locally"] {
        let rect = bounds(name);
        assert!(
            rect.top() >= 204.0 && rect.bottom() < 300.0 && rect.height() < 28.0,
            "{name} visible {rect:?}"
        );
    }
    host.state_mut().end = true;
    host.run();
    assert!(
        host.get_by_label("Last").rect().bottom() <= 300.0,
        "last command {:?} after status {:?}",
        host.get_by_label("Last").rect(),
        host.get_by_label("Saved locally").rect()
    );
    host.get_by_label("Switch").click();
    host.run();
    assert_eq!(host.state().clicks, 1, "pinned click");
    host.state_mut().modal = true;
    host.run();
    let dismiss = host.get_by_label("Dismiss");
    assert!(dismiss.is_focused(), "modal");
    assert!(
        dismiss.rect().top() >= 204.0 && dismiss.rect().bottom() <= 300.0,
        "modal action visible {:?}",
        dismiss.rect()
    );
    assert!(host.output().shapes.iter().rev().any(|clip| matches!(&clip.shape,Shape::Text(text) if text.galley.text() == "Capture" && clip.clip_rect.contains(capture.center()))),"capture painted");
    host.get_by_label("Capture").click();
    host.run();
    assert_eq!(host.state().presses, 1, "one press in front of dialog");
    assert!(host.state().modal, "press does not dismiss modal");
    host.get_by_label("Capture").click_accesskit();
    host.run();
    assert_eq!(host.state().presses, 2, "accessible in front of dialog");
    assert_eq!(host.get_by_label("Switch").rect(), switch, "fixed bounds");
}

#[test]
fn switching_tasks_leaves_the_wide_layout_and_colour_scopes_intact() {
    let keys = [Id::unique("list"), Id::unique("detail")];
    let mut host = Harness::builder()
        .with_size(egui::vec2(1000.0, 600.0))
        .build_ui_state(
            |ui, active: &mut Id| {
                responsive::tasks(ui, 320.0, &keys, *active, |ui, key| {
                    let (mode, label) = if Some(&key) == keys.first() {
                        (Mode::Dark, "List")
                    } else {
                        (Mode::Light, "Detail")
                    };
                    let palette = Palette::brand(mode);
                    ViewTheme::new(palette, Density::Touch, Motion::Reduced).scope(
                        ui,
                        key.with("theme"),
                        |ui| {
                            assert_eq!(ui.visuals().dark_mode, mode.is_dark(), "independent view");
                            ui.add(Action::new(key.with("edit"), label));
                        },
                    );
                });
            },
            Id::unique("detail"),
        );
    let list = host.get_by_label("List").rect();
    let detail = host.get_by_label("Detail").rect();
    assert!(list.right() < detail.left(), "two panes");
    host.key_press(Key::Tab);
    host.key_press(Key::Tab);
    host.run();
    host.set_size(egui::vec2(400.0, 300.0));
    host.run();
    assert!(
        host.query_by_label("List").is_none(),
        "just the current task"
    );
    assert!(
        host.get_by_label("Detail").is_focused(),
        "same field across widths"
    );
    host.set_size(egui::vec2(1000.0, 600.0));
    host.run();
    assert_eq!(host.get_by_label("Detail").rect(), detail, "restore layout");
    assert_eq!(host.get_by_label("List").rect(), list, "restore list");
}
