//! Constrained panel titles and their separate menu target.

use egui::accesskit::Role;
use egui::{
    FontId, Id, Key, Modifiers, PointerButton, Pos2, Rect, Shape, TouchDeviceId, TouchId,
    TouchPhase, Ui, Vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::{Action, Density, Motion, appearance};

#[path = "narrow_panel_tabs/edges.rs"]
mod edges;

const TOUCH_GAP: f32 = 12.0;
const FIRST: &str = "Object catalogue";
const SECOND: &str = "Connection properties and diagnostics";
const THIRD: &str = "Layout details";
const LAST: &str = "Benutzeroberflächeneinstellungen";
const MENU: &str = "Panel actions";

struct State {
    width: f32,
    clip_width: Option<f32>,
    menu_label: &'static str,
    spacing: Option<Vec2>,
    bounds: Rect,
    selected: u8,
    dragged: Vec<u8>,
    activations: usize,
}

fn header(ui: &mut Ui, state: &mut State) {
    let second = Item::tab(23, SECOND);
    #[cfg(feature = "icons")]
    let second = second.icon(flieder_egui::icons::Icon::Settings);
    let entries = [
        Item::tab(11, FIRST),
        second,
        Item::tab(31, THIRD),
        Item::tab(37, LAST),
    ];
    let bar = Bar::new(Id::unique("views"), "Views", &entries);
    if ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::F6)) {
        bar.focus_item(ui, state.selected);
    }
    let menu = Action::flat(Id::unique("menu"), state.menu_label).accessible_name(MENU);
    if let Some(spacing) = state.spacing {
        ui.spacing_mut().item_spacing = spacing;
    }
    ui.set_width(state.width);
    state.bounds = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    if let Some(width) = state.clip_width {
        state.bounds = Rect::from_center_size(
            state.bounds.center(),
            egui::vec2(width, state.bounds.height()),
        );
    }
    ui.set_clip_rect(state.bounds);
    let (event, response) =
        bar.panel_tabs_with(ui, state.selected, menu.width(ui), |ui| ui.add(menu));
    if response.clicked() {
        state.activations += 1;
    }
    match event {
        Some(Event::Select(key)) => state.selected = key,
        Some(Event::Drag(key)) => state.dragged.push(key),
        _ => {}
    }
}

fn window(mode: Mode, density: Density, scale: f32, font: f32) -> Harness<'static, State> {
    Harness::builder()
        .with_size([420.0, 360.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            move |ui, state| {
                let _palette = appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
                ui.style_mut().override_font_id = Some(FontId::proportional(font));
                let editor = ui.button("Editor");
                if ui.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::F6)) {
                    editor.request_focus();
                }
                ui.vertical(|ui| header(ui, state));
            },
            State {
                width: 96.0,
                clip_width: None,
                menu_label: "…",
                spacing: None,
                bounds: Rect::NOTHING,
                selected: 11,
                dragged: Vec::new(),
                activations: 0,
            },
        )
}

fn minimum_gap(density: Density) -> f32 {
    if density == Density::Touch {
        TOUCH_GAP
    } else {
        0.0
    }
}

fn check_targets(host: &Harness<'_, State>, title: &str, density: Density, scale: f32) {
    use egui::emath::GuiRounding;

    let viewport = host.get_by_role_and_label(Role::TabList, "Views").rect();
    let tab = host.get_by_role_and_label(Role::Tab, title);
    let menu = host.get_by_role_and_label(Role::Button, MENU).rect();
    let tolerance = 0.5 / scale;
    let bounds = host.state().bounds;
    assert_eq!(tab.accesskit_node().is_selected(), Some(true), "{title}");
    let caption = host.output().shapes.iter().find_map(|clip| {
        if let Shape::Text(text) = &clip.shape
            && text.galley.text() == title
            && clip
                .clip_rect
                .expand(tolerance)
                .contains_rect(text.visual_bounding_rect())
        {
            return text.galley.rows.first().map(|row| row.text());
        }
        None
    });
    assert!(
        caption
            .as_ref()
            .is_some_and(|text| !text.is_empty() && text != "…"),
        "distinguishable caption {caption:?} in {viewport:?} beside {menu:?}"
    );
    // A horizontal ScrollArea snaps the content origin to pixels, then to the UI grid.
    let top = viewport.top().round_to_pixels(scale).round_ui();
    let strip = viewport.translate(egui::vec2(0.0, top - viewport.top()));
    assert!(
        strip
            .expand2(egui::vec2(tolerance, 0.0))
            .contains_rect(tab.rect()),
        "{title} at {:?} outside {viewport:?} at {scale}",
        tab.rect()
    );
    for rect in [tab.rect(), menu] {
        assert!(
            bounds.expand(tolerance).contains_rect(rect)
                && rect.width() >= density.target()
                && rect.height() >= density.target(),
            "{rect:?} in {bounds:?} at {density:?} / {scale}"
        );
    }
    assert!(
        host.output().shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Text(text)
                if text.galley.text() == host.state().menu_label
                && clip.clip_rect.expand(tolerance).contains_rect(text.visual_bounding_rect()))
        }),
        "unclipped menu caption in {menu:?}"
    );
    assert!(
        !viewport.intersect(menu).is_positive(),
        "separate viewport {viewport:?} and menu {menu:?}"
    );
    assert!(
        (menu.right() - bounds.right()).abs() <= tolerance,
        "menu {menu:?} at the end of {bounds:?}"
    );
    let gap = minimum_gap(density);
    let clearance = menu.min - viewport.max;
    if bounds.width() >= menu.width() + density.target() + gap {
        assert!(
            menu.y_range().contains(tab.rect().center().y) && clearance.x >= gap - tolerance,
            "one row for {viewport:?} and {menu:?}"
        );
    } else {
        assert!(
            clearance.y >= gap - tolerance,
            "separate rows with {gap} points between {viewport:?} and {menu:?}"
        );
    }
}

#[test]
fn the_selected_panel_and_menu_fit_at_the_measured_breakpoint() {
    for mode in Mode::ALL {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for (scale, font) in [(1.25, 14.0), (1.5, 21.0), (1.75, 28.0), (2.0, 14.0)] {
                let mut host = window(mode, density, scale, font);
                let menu = host.get_by_label(MENU).rect();
                let required = density.target() + minimum_gap(density) + menu.width();
                for width in [96.0, required - 1.0, required, required + 2.0, 201.25] {
                    host.state_mut().width = width;
                    host.run();
                    check_targets(&host, FIRST, density, scale);
                }
            }
        }
    }
}

#[test]
fn four_panels_and_their_menu_are_operable_at_96_points() {
    for density in [Density::Compact, Density::Comfortable, Density::Touch] {
        for scale in [1.5, 2.0] {
            let mut host = window(Mode::Dark, density, scale, 14.0);
            let menu = host.get_by_label(MENU).rect();
            assert_eq!(host.get_all_by_role(Role::Tab).count(), 4, "all four tabs");
            for (key, title) in [
                (Key::F6, FIRST),
                (Key::ArrowRight, SECOND),
                (Key::ArrowRight, THIRD),
                (Key::ArrowRight, LAST),
            ] {
                host.key_press(key);
                host.run();
                check_targets(&host, title, density, scale);
                assert!(host.get_by_label(title).is_focused(), "focus on {title}");
                assert_eq!(host.get_by_label(MENU).rect(), menu, "fixed menu");
            }
            host.key_press(Key::Tab);
            host.run();
            let menu_id = host.get_by_label(MENU).accesskit_node().id();
            for width in [108.0, 96.0] {
                host.state_mut().width = width;
                host.run();
                check_targets(&host, LAST, density, scale);
                let menu = host.get_by_label(MENU);
                assert!(menu.is_focused(), "menu focused across reflow");
                assert_eq!(
                    menu.accesskit_node().id(),
                    menu_id,
                    "same menu after reflow"
                );
            }
            host.key_press(Key::Enter);
            host.run();
            assert_eq!(host.state().activations, 1, "keyboard menu activation");
            assert_eq!(host.state().selected, 37, "last panel retained");
        }
    }
}

fn tap(host: &mut Harness<'_, State>, pos: Pos2) {
    host.event(egui::Event::PointerMoved(pos));
    for (phase, pressed) in [(TouchPhase::Start, true), (TouchPhase::End, false)] {
        host.event(egui::Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        });
        host.event(egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        host.step();
    }
    host.event(egui::Event::PointerGone);
    host.run();
}

#[test]
fn touch_keeps_a_clear_gap_across_the_row_break() {
    for scale in [1.5, 2.0] {
        let mut host = window(Mode::Light, Density::Touch, scale, 14.0);
        let menu = host.get_by_label(MENU).rect();
        assert_eq!(menu.size(), Vec2::splat(48.0), "standard touch menu");
        let cases = [
            (95.0, SECOND, 23),
            (96.0, THIRD, 31),
            (107.0, LAST, 37),
            (108.0, FIRST, 11),
            (96.0, LAST, 37),
        ];
        for (index, (width, title, key)) in cases.into_iter().enumerate() {
            host.state_mut().width = width;
            host.run();
            host.get_by_label(title).scroll_to_me();
            host.run();
            let tab = host.get_by_label(title).rect();
            tap(&mut host, tab.center());
            assert_eq!(host.state().selected, key, "tap on {title} at {width}");
            check_targets(&host, title, Density::Touch, scale);
            let menu = host.get_by_label(MENU).rect();
            let strip = host.get_by_role(Role::TabList).rect();
            let gap = if width < 108.0 {
                egui::pos2(menu.center().x, strip.bottom() + TOUCH_GAP / 2.0)
            } else {
                egui::pos2(strip.right() + TOUCH_GAP / 2.0, menu.center().y)
            };
            tap(&mut host, gap);
            assert_eq!(host.state().activations, index, "gap is inert at {width}");
            tap(&mut host, menu.center());
            assert_eq!(
                host.state().activations,
                index + 1,
                "one activation per tap"
            );
            assert_eq!(host.state().selected, key, "menu preserves selection");
        }
    }
}

#[test]
fn wider_touch_commands_move_the_breakpoint() {
    for scale in [1.5, 2.0] {
        let mut host = window(Mode::Dark, Density::Touch, scale, 14.0);
        host.state_mut().spacing = Some(Vec2::ZERO);
        host.state_mut().menu_label = "More";
        host.run();
        let width = host.get_by_label(MENU).rect().width();
        assert!(width > 48.0, "wider command");
        let required = 48.0 + TOUCH_GAP + width;
        for available in [108.0, required - 1.0, required] {
            host.state_mut().width = available;
            host.run();
            check_targets(&host, FIRST, Density::Touch, scale);
        }
    }
}

#[test]
fn the_touch_header_uses_the_visible_width_after_clipping() {
    for scale in [1.5, 2.0] {
        let mut host = window(Mode::Dark, Density::Touch, scale, 14.0);
        host.key_press(Key::F6);
        host.run();
        host.key_press(Key::End);
        host.run();
        host.state_mut().width = 180.0;
        for width in [96.0, 108.0, 107.0, 180.0] {
            host.state_mut().clip_width = Some(width);
            host.run();
            check_targets(&host, LAST, Density::Touch, scale);
            assert!(
                host.get_by_label(LAST).is_focused(),
                "focus in clip at {width}"
            );
        }
    }
}

#[test]
fn keyboard_focus_and_external_selection_reveal_the_complete_target() {
    let density = Density::Touch;
    let scale = 1.5;
    let mut host = window(Mode::Dark, density, scale, 21.0);
    host.get_by_label("Editor").focus();
    host.run();
    host.state_mut().selected = 37;
    host.run();
    check_targets(&host, LAST, density, scale);
    assert!(
        host.get_by_label("Editor").is_focused(),
        "host retains focus"
    );
    host.key_press(Key::F6);
    host.run();
    let id = host.get_by_label(LAST).accesskit_node().id();
    for width in [95.0, 96.0, 107.0, 108.0, 176.5, 96.0] {
        host.state_mut().width = width;
        host.run();
        check_targets(&host, LAST, density, scale);
        let last = host.get_by_label(LAST);
        assert!(last.is_focused(), "F6 reaches the active panel");
        assert_eq!(last.accesskit_node().id(), id, "identity across reflow");
    }
    for (key, title) in [
        (Key::Home, FIRST),
        (Key::ArrowRight, SECOND),
        (Key::End, LAST),
    ] {
        host.key_press(key);
        host.run();
        check_targets(&host, title, density, scale);
        assert!(host.get_by_label(title).is_focused(), "keyboard on {title}");
    }
    host.key_press_modifiers(Modifiers::SHIFT, Key::F6);
    host.run();
    assert!(host.get_by_label("Editor").is_focused(), "return to editor");
}

#[test]
fn scrolling_to_an_inactive_panel_preserves_the_menu_and_the_drag_source() {
    for density in [Density::Comfortable, Density::Touch] {
        let mut host = window(Mode::Light, density, 1.5, 14.0);
        let menu = host.get_by_label(MENU).rect();
        host.get_by_label(MENU).click();
        host.run();
        assert_eq!(host.state().activations, 1, "menu activation");
        host.get_by_label(SECOND).scroll_to_me();
        host.run();
        let viewport = host.get_by_role(Role::TabList);
        let tab = host.get_by_label(SECOND).rect();
        assert!(
            viewport
                .accesskit_node()
                .scroll_x()
                .is_some_and(|x| x > 0.0)
                && viewport.rect().expand(0.5 / 1.5).contains_rect(tab),
            "scroll to {tab:?} in {:?}",
            viewport.rect()
        );
        assert_eq!(host.get_by_label(MENU).rect(), menu, "fixed menu");
        let pos = tab.center();
        host.event(egui::Event::PointerMoved(pos));
        host.event(egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        host.run();
        host.event(egui::Event::PointerMoved(pos + egui::vec2(0.0, 36.0)));
        host.run();
        assert_eq!(
            host.state().dragged,
            [23],
            "drag the visible inactive panel"
        );
        assert_eq!(host.state().selected, 11, "drag preserves selection");
        assert_eq!(host.state().activations, 1, "no extra menu activation");
    }
}
