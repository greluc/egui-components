//! Content bounds and host-routed focus in separate panel windows.

use egui::accesskit::{Action, Role};
use egui::{FontId, Id, Key, Modifiers, Rect, Ui, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{self, Bar, Item};
use flieder_egui::{Density, Motion, appearance};

const TITLE: &str = "Ausgelagerte Ansicht für die verfügbaren Arbeitsschritte";

#[test]
fn the_named_panel_covers_the_filled_task_without_adding_a_focus_stop() -> Result<(), &'static str>
{
    for mode in Mode::ALL {
        for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
            let host = Harness::builder()
                .with_size([400.0, 300.0])
                .with_pixels_per_point(scale)
                .build_ui_state(
                    |ui, bounds| {
                        let _palette = appearance::brand(
                            ui.style_mut(),
                            mode,
                            Density::Comfortable,
                            Motion::Reduced,
                        );
                        ui.style_mut().override_font_id = Some(FontId::proportional(28.0));
                        ui.label("Details");
                        *bounds = ui.available_rect_before_wrap();
                        let panel = navigation::tab_panel(ui, Id::unique("details"), TITLE, |ui| {
                            ui.set_min_size(ui.available_size());
                            ui.button("Bearbeiten")
                        });
                        assert!(panel.response.rect.contains_rect(panel.inner.rect), "body");
                    },
                    Rect::NOTHING,
                );
            let group = host.get_by_role_and_label(Role::TabPanel, TITLE);
            let node = group.accesskit_node().data();
            node.bounds().ok_or("missing panel bounds")?;
            assert_eq!(
                group.rect(),
                *host.state(),
                "task area at {mode:?} / {scale}"
            );
            assert!(!node.supports_action(Action::Focus), "no panel focus stop");
            let action = group.get_by_role_and_label(Role::Button, "Bearbeiten");
            assert!(
                group.rect().contains_rect(action.rect()),
                "action inside task"
            );
        }
    }
    Ok(())
}

#[test]
fn disabled_content_reports_its_own_clip_without_shrinking_the_layout() {
    let host = Harness::builder().with_size([400.0, 300.0]).build_ui_state(
        |ui, clip| {
            ui.disable();
            let result = navigation::tab_panel(ui, Id::unique("disabled"), TITLE, |ui| {
                let body = ui.available_rect_before_wrap();
                *clip = body.shrink(16.0);
                ui.set_clip_rect(*clip);
                ui.set_min_size(body.size());
                ui.button("Öffnen")
            });
            assert!(
                result.response.rect.width() > clip.width(),
                "layout remains full"
            );
        },
        Rect::NOTHING,
    );
    let group = host.get_by_role_and_label(Role::TabPanel, TITLE);
    let node = group.accesskit_node().data();
    assert!(node.is_disabled(), "disabled panel");
    assert!(node.clips_children(), "children respect the panel clip");
    assert_eq!(group.rect(), *host.state(), "child viewport");
    let action = group.get_by_role_and_label(Role::Button, "Öffnen");
    assert!(action.accesskit_node().is_disabled(), "disabled content");
}

fn window(ui: &mut Ui) {
    let id = Id::unique((ui.ctx().viewport_id(), "window"));
    let status = ui.button("Status");
    let entries = [Item::tab(1, "Details"), Item::tab(2, "Verlauf")];
    let bar = Bar::new(id.with("tabs"), "Ansichten", &entries);
    if ui.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::F6)) {
        status.request_focus();
    } else if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F6)) {
        bar.focus_item(ui, 1);
    }
    let _event = bar.panel_tabs(ui, 1);
    navigation::tab_panel(ui, id.with("details"), TITLE, |ui| {
        let _action = ui.button("Bearbeiten");
    });
}

#[test]
fn a_detached_window_routes_focus_between_its_tab_and_content() {
    let mut host = Harness::builder()
        .with_context_setup(|ctx| ctx.set_embed_viewports(false))
        .with_size([400.0, 300.0])
        .build_ui(window);
    let main = host.get_by_role(Role::TabPanel).accesskit_node().id();
    let child = ViewportId(Id::unique("detached"));
    let input = host.input_mut();
    input.viewport_id = child;
    let info = input.viewports.entry(child).or_default();
    info.parent = Some(ViewportId::ROOT);
    info.native_pixels_per_point = Some(2.0);
    host.set_size(egui::vec2(400.0, 300.0));
    host.step();
    let group = host.get_by_role_and_label(Role::TabPanel, TITLE);
    let panel = group.accesskit_node().id();
    assert_ne!(panel, main, "separate viewport identities");
    let first = group.get_by_role_and_label(Role::Button, "Bearbeiten");
    assert_eq!(group.rect(), first.rect(), "short contents keep their size");
    host.get_by_label("Status").focus();
    host.step();
    host.key_press(Key::F6);
    host.step();
    let tabs = host.get_by_role_and_label(Role::TabList, "Ansichten");
    let active = tabs.get_by_role_and_label(Role::Tab, "Details");
    assert!(active.is_focused(), "host routes F6 to the active tab");
    host.key_press(Key::Tab);
    host.step();
    let group = host.get_by_role_and_label(Role::TabPanel, TITLE);
    assert_eq!(group.accesskit_node().id(), panel, "stable content scope");
    assert!(
        group.get_by_label("Bearbeiten").is_focused(),
        "Tab enters content"
    );
    host.key_press_modifiers(Modifiers::SHIFT, Key::F6);
    host.step();
    assert!(
        host.get_by_label("Status").is_focused(),
        "host routes Shift+F6"
    );
}
