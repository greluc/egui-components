//! Return focus and independent scroll positions in a compact workspace.

#[path = "details_scroll/opening.rs"]
mod opening;
#[path = "details_scroll/tree.rs"]
mod tree;

use egui::accesskit::Role;
use egui::{
    Id, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, Rect, ScrollArea, TouchPhase, Ui,
    UiBuilder,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::workspace::{self, Details, Pane};
use flieder_egui::{Action, Density, Motion, appearance};

fn viewport() -> Rect {
    Rect::from_min_size(egui::pos2(40.0, 108.0), egui::vec2(560.0, 257.0))
}

fn panel(ui: &mut Ui) -> Ui {
    ui.new_child(UiBuilder::new().max_rect(viewport()))
}

fn scroll_preview<T>(host: &mut Harness<'_, T>, point: Pos2, distance: f32) {
    host.event(egui::Event::PointerMoved(point));
    host.event(egui::Event::MouseWheel {
        source: MouseWheelSource::Unknown,
        unit: MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -distance),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    host.run();
}

#[derive(Default)]
struct Catalogue {
    route: Details,
    mode: Mode,
    density: Density,
    translated: bool,
    position: Option<[f32; 2]>,
    outer: f32,
    inner: f32,
    viewport: Option<Rect>,
}

fn catalogue(ui: &mut Ui, model: &mut Catalogue) {
    show_catalogue(ui, model, &["Search", "Filter", "Sort"]);
}

fn show_catalogue(ui: &mut Ui, model: &mut Catalogue, filters: &[&str]) {
    let _palette = appearance::brand(ui.style_mut(), model.mode, model.density, Motion::Reduced);
    let mut outer = ScrollArea::vertical().id_salt("workspace").animated(false);
    let initial = model.position.take();
    if let Some([page, _]) = initial {
        outer = outer.vertical_scroll_offset(page);
    }
    let page = outer.show(ui, |ui| {
        for &title in filters {
            ui.add(Action::new(Id::unique(title), title));
        }
        let size = egui::vec2(560.0, 490.0);
        ui.allocate_ui(size, |ui| {
            ui.set_min_size(size);
            let mut open = false;
            let (details, back, row) = if model.translated {
                ("Eigenschaften", "Zurück", "Objekt")
            } else {
                ("Details", "Back", "Record")
            };
            model.route.show(
                ui,
                Id::unique("catalogue"),
                details,
                back,
                |ui, pane| match pane {
                    Pane::List => {
                        let mut inner = ScrollArea::vertical().id_salt("rows").animated(false);
                        if let Some([_, list]) = initial {
                            inner = inner.vertical_scroll_offset(list);
                        }
                        let rows = inner.show(ui, |ui| {
                            for index in 0..40 {
                                let card = workspace::card(
                                    ui,
                                    Id::unique(("row", index)),
                                    &format!("{row} {index}"),
                                    false,
                                    egui::vec2(240.0, 44.0),
                                    |_, _| {},
                                );
                                open |= card.clicked();
                            }
                        });
                        model.inner = rows.state.clamped_offset().y;
                    }
                    Pane::Inspector => {
                        ui.label("Inspector");
                        ui.allocate_space(egui::vec2(180.0, 60.0));
                        ui.label("Preview");
                    }
                },
            );
            if open {
                model.route.select(Pane::Inspector);
            }
        });
    });
    model.outer = page.state.clamped_offset().y;
    model.viewport = Some(page.inner_rect);
}

#[test]
fn a_deep_selection_reveals_back_and_restores_the_row_and_both_scroll_positions() {
    for scale in [1.0, 1.25, 1.5, 1.75, 2.0] {
        let mut host = Harness::builder()
            .with_size([640.0, 400.0])
            .with_pixels_per_point(scale)
            .build_ui_state(
                catalogue,
                Catalogue {
                    position: Some([200.0, 850.0]),
                    ..Catalogue::default()
                },
            );
        let page = host.state().viewport.unwrap_or(Rect::NOTHING);
        let row = host.get_by_role_and_label(Role::Button, "Record 22");
        assert!(
            page.contains_rect(row.rect()),
            "deep row {:?} inside {page:?}",
            row.rect()
        );
        assert!(
            !page.contains_rect(host.get_by_label("Details").rect()),
            "route starts outside"
        );
        row.focus();
        host.run();
        let original = host.get_by_label("Record 22");
        let id = original.accesskit_node().id();
        let bounds = original.rect();
        let (outer, inner) = (host.state().outer, host.state().inner);
        assert!(outer > 0.0 && inner > 0.0, "both areas scrolled");
        host.key_press(Key::Enter);
        host.run();
        let back = host.get_by_role_and_label(Role::Button, "Back");
        assert!(back.is_focused(), "back receives focus");
        assert!(
            page.contains_rect(back.rect()),
            "back {:?} visible in {page:?}",
            back.rect()
        );
        host.state_mut().translated = true;
        host.run();
        assert!(
            host.get_by_label("Zurück").is_focused(),
            "language keeps focus"
        );
        host.key_press(Key::Enter);
        host.run();
        let row = host.get_by_role_and_label(Role::Button, "Objekt 22");
        assert!(row.is_focused(), "focus returns to the opener");
        assert_eq!(row.accesskit_node().id(), id, "stable across languages");
        assert_eq!(
            row.rect(),
            bounds,
            "original row at {scale}, offsets {outer:?} / {inner:?} => {:?} / {:?}",
            host.state().outer,
            host.state().inner
        );
        assert_eq!(
            [host.state().outer, host.state().inner],
            [outer, inner],
            "independent scroll positions"
        );
    }
}

#[test]
fn the_clicked_row_wins_over_previously_focused_content() {
    for assistive in [false, true] {
        let mut host = Harness::builder()
            .with_size([640.0, 400.0])
            .build_ui_state(catalogue, Catalogue::default());
        host.get_by_label("Record 0").focus();
        host.run();
        let target = host.get_by_label("Record 2");
        if assistive {
            target.click_accesskit();
        } else {
            target.click();
        }
        host.run();
        assert!(host.get_by_label("Back").is_focused(), "back target");
        host.key_press(Key::Enter);
        host.run();
        assert!(host.get_by_label("Record 2").is_focused(), "clicked opener");
    }
}

#[test]
fn the_host_can_disable_details_without_disabling_the_list() {
    let mut model = Catalogue::default();
    model.route.set_inspector_enabled(false);
    model.route.select(Pane::Inspector);
    let mut host = Harness::builder()
        .with_size([640.0, 400.0])
        .build_ui_state(catalogue, model);
    let details = host.get_by_label("Details");
    assert!(
        details.accesskit_node().is_disabled(),
        "no current selection"
    );
    details.click_accesskit();
    host.run();
    assert!(host.query_by_label("Back").is_none(), "blocked route");
    assert!(
        !host.get_by_label("Record 1").accesskit_node().is_disabled(),
        "list remains active"
    );
    host.state_mut().route.set_inspector_enabled(true);
    host.run();
    host.get_by_label("Details").click();
    host.run();
    assert!(
        host.get_by_label("Back").is_focused(),
        "available after selection"
    );
    host.state_mut().route.set_inspector_enabled(false);
    host.run();
    assert!(
        host.get_by_label("Details").accesskit_node().is_disabled(),
        "selection cleared"
    );
    assert!(host.query_by_label("Inspector").is_none(), "list restored");
}
