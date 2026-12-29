//! A disabled command can explain its state without using an extra line in the menu.

use egui::accesskit::{Action, Role};
use egui::{FontId, Id, Key, Pos2, Rect, Shape, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, HarnessBuilder};
use flieder_egui::design::{Mode, metrics};
use flieder_egui::navigation::{Bar, ContextMenuOutcome, Event, Item, MenuSpace};
use flieder_egui::{Density, Motion, appearance};

#[path = "reason_tooltip/reader.rs"]
mod reader;

const UNDO: &str = "Rückgängig";
const REASON: &str = "Bisher ist nichts geändert.";
const REDO: &str = "Wiederholen";

fn draw_edit(ui: &mut Ui, events: &mut Vec<Event<u8>>, mode: Mode) {
    let _palette = appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
    let commands = [
        Item::command(1, "Kopieren"),
        Item::command(2, UNDO).disabled_with_tooltip(REASON),
        Item::command(3, REDO).disabled(),
    ];
    let titles = [Item::submenu(0, "Bearbeiten", &commands)];
    let space = MenuSpace {
        available: ui.available_size(),
        fixed_height: 0.0,
        content_height: 48.0,
    };
    events.extend(
        Bar::new(Id::unique("commands"), "Menü", &titles)
            .focus_disabled()
            .responsive_menu_bar(ui, space),
    );
}

fn open() -> Harness<'static, Vec<Event<u8>>> {
    let mut host =
        Harness::new_ui_state(|ui, events| draw_edit(ui, events, Mode::Dark), Vec::new());
    for key in [Key::F10, Key::ArrowDown] {
        host.key_press(key);
        host.run();
    }
    host
}

fn assert_closed(host: &Harness<'_, Vec<Event<u8>>>) {
    let undo = host.get_by_role_and_label(Role::MenuItem, UNDO);
    assert_eq!(
        undo.accesskit_node().description().as_deref(),
        Some(REASON),
        "the description outlives the tooltip"
    );
    assert!(host.query_by_value(REASON).is_none(), "no inline text");
    assert!(host.query_by_role(Role::Tooltip).is_none(), "no popup");
}

fn assert_explained(host: &Harness<'_, Vec<Event<u8>>>) {
    let tooltip = host.get_by_role(Role::Tooltip);
    let label = tooltip.get_by_value(REASON);
    assert_eq!(
        label.accesskit_node().role(),
        Role::Label,
        "one explanation"
    );
    for node in [tooltip, label] {
        assert!(
            !node.accesskit_node().data().supports_action(Action::Focus),
            "passive tooltip"
        );
    }
    let undo = host.get_by_role_and_label(Role::MenuItem, UNDO);
    assert_eq!(
        undo.accesskit_node().description().as_deref(),
        Some(REASON),
        "same spoken and visible reason"
    );
    assert!(undo.accesskit_node().is_disabled(), "still unavailable");
    assert!(host.state().is_empty(), "no dispatch");
}

#[test]
fn hover_opens_one_tooltip_without_moving_focus_or_growing_the_row() {
    let mut host = open();
    assert_closed(&host);
    let undo = host.get_by_label(UNDO);
    let row = undo.rect();
    assert_eq!(
        row.height(),
        host.get_by_label(REDO).rect().height(),
        "no extra line"
    );
    undo.hover();
    host.run();
    assert_explained(&host);
    assert_eq!(row, host.get_by_label(UNDO).rect(), "stationary row");
    assert!(
        host.get_by_label("Kopieren").is_focused(),
        "hover preserves focus"
    );
    host.get_by_label(REDO).hover();
    host.run();
    assert_closed(&host);
}

#[test]
fn arrows_and_hover_share_one_explanation_without_enabling_the_command() {
    let mut host = open();
    host.key_press(Key::ArrowDown);
    host.run();
    assert_explained(&host);
    host.key_press(Key::Enter);
    host.run();
    assert_explained(&host);
    assert!(host.get_by_label(UNDO).is_focused(), "Enter keeps focus");
    host.get_by_label(UNDO).hover();
    host.run();
    assert_explained(&host);
    host.get_by_label(REDO).hover();
    host.run();
    host.key_press(Key::ArrowDown);
    host.run();
    assert_closed(&host);
    let redo = host.get_by_label(REDO);
    assert!(redo.is_focused(), "reachable without an explanation");
    assert_eq!(
        redo.accesskit_node().description(),
        None,
        "no invented description"
    );
    host.get_by_label(UNDO).focus();
    host.run();
    assert_explained(&host);
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.query_by_role(Role::Tooltip).is_none(),
        "dismissed with the menu"
    );
}

const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, egui::pos2(400.0, 300.0));

fn large_window<State>() -> HarnessBuilder<State> {
    let builder = Harness::builder()
        .with_size(SCREEN.size())
        .with_pixels_per_point(2.0);
    #[cfg(feature = "noto-sans")]
    let builder = builder.with_context_setup(|ctx| {
        use egui::FontDefinitions;
        use flieder_egui::typography;

        let mut fonts = FontDefinitions::default();
        typography::install(&mut fonts);
        ctx.set_fonts(fonts);
    });
    builder
}

fn edge_menu(
    anchor: Pos2,
    mode: Mode,
    undo: &'static str,
    reason: &'static str,
) -> Harness<'static> {
    let mut request = Some(anchor);
    let builder = large_window();
    builder.build_ui(move |ui| {
        let _palette = appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
        ui.style_mut().override_font_id =
            Some(FontId::proportional(3.0 * f32::from(metrics::BODY)));
        let opener = ui.button("A");
        let commands = [
            Item::command(1, undo).disabled_with_tooltip(reason),
            Item::command(2, "B"),
        ];
        let result = Bar::new(Id::unique("context"), "Commands", &commands)
            .focus_disabled()
            .context_menu_outcome_at(ui, &opener, request.take());
        assert_eq!(result, ContextMenuOutcome::Open, "the menu stays open");
    })
}

#[test]
fn large_font_menu_bar_keeps_the_tooltip_after_scrolling_to_undo() {
    for mode in Mode::ALL {
        assert_scrolled(mode);
    }
}

fn assert_scrolled(mode: Mode) {
    let mut host = large_window().build_ui_state(
        |ui, events| {
            ui.style_mut().override_font_id =
                Some(FontId::proportional(3.0 * f32::from(metrics::BODY)));
            draw_edit(ui, events, mode);
        },
        Vec::new(),
    );
    for key in [Key::F10, Key::ArrowDown, Key::ArrowDown] {
        host.key_press(key);
        host.run();
    }
    let undo = host.get_by_label(UNDO);
    let row = undo.rect();
    assert!(undo.is_focused(), "arrow reaches Undo");
    assert!(
        host.output().shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Text(text) if text.galley.text() == UNDO)
                && clip.clip_rect.contains_rect(row)
        }),
        "scrolled command stays visible at {row:?}"
    );
    assert!(
        host.query_by_role(Role::Tooltip).is_some(),
        "tooltip at row {row:?}"
    );
    let tooltip = host.get_by_value(REASON).rect();
    assert!(SCREEN.contains_rect(tooltip), "visible explanation");
    assert!(!tooltip.intersects(row), "Undo is unobscured");
    let title = host
        .get_by_role_and_label(Role::MenuItem, "Bearbeiten")
        .rect();
    assert!(
        !tooltip.intersects(title),
        "title {title:?} stays clear of {tooltip:?}, row {row:?}"
    );
}

#[test]
fn a_reason_too_tall_to_fit_stays_accessible() {
    let text = "This explanation includes\nmore lines\nthan the screen\ncan display\nalongside a command\nat large text sizes.";
    let mut host = edge_menu(SCREEN.right_bottom(), Mode::Dark, "Undo", text);
    host.run();
    let undo = host.get_by_label("Undo");
    assert!(undo.is_focused(), "the command keeps focus");
    let ring = undo
        .rect()
        .expand(f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH));
    assert!(
        host.output().shapes.iter().any(|clip| {
            matches!(&clip.shape, Shape::Rect(shape)
            if shape.rect == undo.rect().expand(f32::from(metrics::FOCUS_GAP))
                && clip.clip_rect.contains_rect(ring))
        }),
        "complete focus outline beside help"
    );
    assert_eq!(
        undo.accesskit_node().description().as_deref(),
        Some(text),
        "complete description"
    );
    assert!(
        host.query_by_role(Role::Tooltip).is_none(),
        "avoid covering commands"
    );
    let help = host.get_by_role_and_label(Role::Button, "?");
    assert!(SCREEN.contains_rect(help.rect()), "visible help");
    assert!(!undo.rect().intersects(help.rect()), "separate targets");
    assert!(
        help.accesskit_node().data().supports_action(Action::Click),
        "assistive opening"
    );
    let owner = undo.accesskit_node().id();
    host.key_press(Key::F1);
    host.run();
    assert!(
        host.query_by_value(text).is_some(),
        "F1 reveals the full reason"
    );
    host.key_press(Key::End);
    host.run();
    let region = host.get_by_role_and_label(Role::ScrollView, "Undo");
    let scroll = region.accesskit_node().data();
    assert!(
        scroll.scroll_y_max().is_some_and(|end| end > 0.0),
        "independent overflow"
    );
    assert_eq!(scroll.scroll_y(), scroll.scroll_y_max(), "last line");
    host.key_press(Key::Escape);
    host.run();
    let restored = host.get_by_role_and_label(Role::MenuItem, "Undo");
    assert_eq!(restored.accesskit_node().id(), owner, "same command");
    assert!(restored.is_focused(), "focus returned to Undo");
    host.key_press(Key::ArrowDown);
    host.run();
    assert!(host.get_by_label("B").is_focused(), "resume navigation");
}

#[test]
fn large_text_wraps_clear_of_the_menu_at_every_corner() -> Result<(), &'static str> {
    for mode in Mode::ALL {
        for (undo, reason) in [(UNDO, REASON), ("Undo", "Nothing has changed.")] {
            for anchor in [
                egui::pos2(200.0, 115.0),
                SCREEN.left_top(),
                SCREEN.right_top(),
                SCREEN.left_bottom(),
                SCREEN.right_bottom(),
                SCREEN.center(),
                egui::pos2(52.0, 62.0),
            ] {
                let mut host = edge_menu(anchor, mode, undo, reason);
                host.run();
                assert!(
                    host.get_by_label(undo).is_focused(),
                    "context focus at {anchor:?}"
                );
                let row = host.get_by_label(undo).rect();
                let rows = row.union(host.get_by_label("B").rect());
                let menu = host.output().shapes.iter().find_map(|clip| {
                    if let Shape::Text(text) = &clip.shape
                        && text.galley.text() == undo
                    {
                        Some(clip.clip_rect.intersect(rows))
                    } else {
                        None
                    }
                });
                let menu = menu.ok_or("missing command caption")?;
                assert!(menu.contains_rect(row), "visible {undo} at {anchor:?}");
                assert!(
                    host.query_by_role_and_label(Role::Button, "?").is_none(),
                    "no redundant help"
                );
                assert!(
                    host.query_by_role(Role::Tooltip).is_some(),
                    "tooltip at {anchor:?} for {undo}, menu {menu:?}"
                );
                let tooltip = host.get_by_role(Role::Tooltip).get_by_value(reason).rect();
                assert!(
                    !menu.intersects(tooltip),
                    "menu {menu:?} and tooltip {tooltip:?} at {anchor:?}"
                );
                assert!(
                    SCREEN.contains_rect(tooltip),
                    "{tooltip:?} stays in the viewport"
                );
                assert!(
                    host.output().shapes.iter().any(|clip| {
                        let Shape::Text(text) = &clip.shape else {
                            return false;
                        };
                        let bounds = Rect::from_min_size(text.pos, text.galley.size());
                        text.galley.text() == reason
                            && text.galley.rows.len() > 1
                            && !text.galley.elided
                            && text.galley.job.sections.first().is_some_and(|section| {
                                section.format.font_id.size >= 3.0 * f32::from(metrics::BODY)
                            })
                            && tooltip.contains_rect(bounds)
                            && clip.clip_rect.contains_rect(bounds)
                    }),
                    "full explanation in {mode:?} at {anchor:?}, menu {menu:?}, tooltip {tooltip:?}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn disabled_without_a_reason_never_offers_help() {
    let mut host = open();
    for key in [Key::ArrowDown, Key::ArrowDown, Key::F1, Key::Enter] {
        host.key_press(key);
        host.run();
    }
    assert!(
        host.get_by_label(REDO).is_focused(),
        "stay on the disabled command"
    );
    assert!(
        host.query_by_role(Role::Button).is_none(),
        "no help or close action"
    );
    assert!(host.query_by_role(Role::Tooltip).is_none(), "no tooltip");
    assert!(host.state().is_empty(), "disabled command");
}
