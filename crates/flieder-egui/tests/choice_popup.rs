//! Long localised values, keyboard preview and list geometry on a small screen.

use egui::accesskit::{Action, ActionRequest, Role};
use egui::{Event, FontId, Id, Key, Modifiers, Rect, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode, metrics};
use flieder_egui::inputs::{Bridge, Choice, Choices};
use flieder_egui::{Motion, appearance};

const LABEL: &str = "Ansicht";
const CURRENT: &str = "Gemeinsame\nAnzeige";
const MATCH: &str = "Übersicht Ost";
const LONG: &str = "Übersicht der gemeinsamen Einstellungen für alle Arbeitsplätze";
const FRAMES_PER_SECOND: u16 = 60;
const ITEMS: [Choice<'static, u8>; 5] = [
    Choice::new(1, CURRENT),
    Choice::new(2, "Übergang"),
    Choice::new(3, "Übersicht West").disabled(),
    Choice::new(4, LONG),
    Choice::new(5, MATCH),
];

struct Host {
    mode: Mode,
    selected: u8,
    enabled: bool,
}

fn draw(ui: &mut Ui, host: &mut Host) {
    let _palette = appearance::brand(ui.style_mut(), host.mode, Density::Touch, Motion::Reduced);
    ui.style_mut().override_font_id = Some(FontId::proportional(3.0 * f32::from(metrics::BODY)));
    let choices = Choices::new(Id::unique("view"), LABEL, &ITEMS)
        .access_key(Key::A)
        .bridge(Bridge::AtSpi);
    if let Some(next) = ui
        .add_enabled_ui(host.enabled, |ui| choices.combo(ui, host.selected))
        .inner
    {
        host.selected = next;
    }
}

fn window(mode: Mode) -> Harness<'static, Host> {
    let builder = Harness::builder()
        .with_step_dt(1.0 / f32::from(FRAMES_PER_SECOND))
        .with_size(egui::vec2(400.0, 300.0))
        .with_pixels_per_point(2.0);
    #[cfg(feature = "noto-sans")]
    let builder = builder.with_context_setup(|ctx| {
        use flieder_egui::typography;

        let mut fonts = egui::FontDefinitions::default();
        typography::install(&mut fonts);
        ctx.set_fonts(fonts);
    });
    builder.build_ui_state(
        draw,
        Host {
            mode,
            selected: 1,
            enabled: true,
        },
    )
}

fn open(host: &mut Harness<'_, Host>) {
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::Enter);
    host.run();
}

#[test]
fn long_values_fit_the_screen_and_wrap_within_the_list() {
    let bounds = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
    for mode in Mode::ALL {
        let mut host = window(mode);
        let field = host.get_by_role_and_label(Role::ComboBox, LABEL);
        assert_eq!(
            field.accesskit_node().data().value(),
            Some(CURRENT),
            "full value"
        );
        assert!(
            field.rect().height() >= 96.0 && bounds.contains_rect(field.rect()),
            "field {:?}",
            field.rect()
        );
        open(&mut host);
        let list = host.get_by_role_and_label(Role::ListBox, LABEL);
        assert!(
            list.accesskit_node().data().bounds().is_some(),
            "list exposes its viewport"
        );
        assert!(bounds.contains_rect(list.rect()), "popup {:?}", list.rect());
        let active = list.get_by_role_and_label(Role::ListBoxOption, CURRENT);
        assert!(
            active.is_focused() && list.rect().contains_rect(active.rect()),
            "visible current {:?} in {:?}",
            active.rect(),
            list.rect()
        );
        for item in list.query_all_by_role(Role::ListBoxOption) {
            assert!(
                item.rect().width() <= list.rect().width() && item.rect().height() >= 48.0,
                "wrapped {:?}",
                item.rect()
            );
        }
    }
}

#[test]
fn typing_a_prefix_across_frames_previews_until_enter() {
    let mut host = window(Mode::Dark);
    open(&mut host);
    for text in ["ü", "B", "ers", "icht", " ", "O"] {
        if text == " " {
            host.key_press(Key::Space);
        }
        host.event(Event::Text(text.into()));
        host.run();
    }
    let preview = host.get_by_role_and_label(Role::ListBoxOption, MATCH);
    assert!(
        preview.is_focused() && preview.accesskit_node().data().is_selected() == Some(true),
        "preview follows the accumulated prefix"
    );
    assert_eq!(host.state().selected, 1, "preview only");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().selected, 5, "confirmed");
    assert!(
        host.get_by_role(Role::ComboBox).is_focused(),
        "back to the field"
    );
}

#[test]
fn keyboard_extremes_scroll_and_a_long_selection_fits_the_field() {
    let mut host = window(Mode::LightContrast);
    open(&mut host);
    for (key, text) in [(Key::End, MATCH), (Key::Home, CURRENT), (Key::End, MATCH)] {
        host.key_press(key);
        host.run();
        let item = host.get_by_role_and_label(Role::ListBoxOption, text);
        assert!(item.is_focused(), "{key:?} focuses {text}");
        assert!(
            item.rect().top() >= 0.0 && item.rect().bottom() <= 300.0,
            "visible {text}"
        );
    }
    host.key_press(Key::ArrowUp);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    let field = host.get_by_role(Role::ComboBox);
    assert_eq!(
        field.accesskit_node().data().value(),
        Some(LONG),
        "full value"
    );
    assert!(
        field.rect().bottom() <= 300.0,
        "bounded field {:?}",
        field.rect()
    );
}

#[test]
fn a_value_taller_than_the_window_stays_within_the_screen() {
    let mut host = window(Mode::Light);
    host.state_mut().selected = 4;
    host.run();
    let field = host.get_by_role(Role::ComboBox);
    assert!(
        field.rect().bottom() <= 300.0,
        "bounded field {:?}",
        field.rect()
    );
    assert_eq!(
        field.accesskit_node().data().value(),
        Some(LONG),
        "full value"
    );
    field.click();
    host.run();
    assert!(
        host.get_by_role_and_label(Role::ListBoxOption, LONG)
            .is_focused(),
        "clicking the long value opens the list"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_role(Role::ComboBox).is_focused(),
        "cancel returns to long value"
    );
}

#[test]
fn local_access_key_opens_the_named_list_only_when_enabled() {
    let mut host = window(Mode::DarkContrast);
    let field = host.get_by_role_and_label(Role::ComboBox, LABEL);
    assert_eq!(
        field.accesskit_node().data().access_key(),
        Some("A"),
        "local access key"
    );
    host.key_press_modifiers(Modifiers::ALT, Key::A);
    host.run();
    assert!(
        host.get_by_role_and_label(Role::ListBoxOption, CURRENT)
            .is_focused(),
        "opens at the current choice"
    );
    host.key_press(Key::Escape);
    host.run();
    assert!(
        host.get_by_role(Role::ComboBox).is_focused(),
        "returns to field"
    );
    host.state_mut().enabled = false;
    host.run();
    host.key_press_modifiers(Modifiers::ALT, Key::A);
    host.run();
    assert!(
        host.query_by_role(Role::ListBox).is_none(),
        "no activation when disabled"
    );
}

fn request(host: &mut Harness<'_, Host>, action: Action) {
    let field = host.get_by_role(Role::ComboBox);
    let (target_node, target_tree) = field.accesskit_node().locate();
    assert!(
        field.accesskit_node().data().supports_action(action),
        "field offers {action:?}"
    );
    host.event(Event::AccessKitActionRequest(ActionRequest {
        action,
        target_node,
        target_tree,
        data: None,
    }));
    host.run();
}

#[test]
fn assistive_navigation_reveals_offscreen_choices_and_cancels_the_preview() {
    let mut host = window(Mode::Light);
    request(&mut host, Action::Expand);
    host.get_by_role_and_label(Role::ListBoxOption, MATCH)
        .focus();
    host.run();
    let list = host.get_by_role(Role::ListBox);
    let item = list.get_by_role_and_label(Role::ListBoxOption, MATCH);
    assert!(
        item.is_focused() && list.rect().contains_rect(item.rect()),
        "visible assistive focus"
    );
    assert_eq!(
        item.accesskit_node().data().is_selected(),
        Some(true),
        "selected preview"
    );
    assert_eq!(
        list.query_all_by_role(Role::ListBoxOption)
            .filter(|n| n.accesskit_node().data().is_selected() == Some(true))
            .count(),
        1,
        "single selection"
    );
    request(&mut host, Action::Collapse);
    assert_eq!(host.state().selected, 1, "cancel leaves value unchanged");
    assert!(
        host.get_by_role(Role::ComboBox).is_focused(),
        "field receives focus"
    );
    let value = host.get_by_role_and_label(Role::MenuListOption, CURRENT);
    assert_eq!(
        value.accesskit_node().data().is_selected(),
        Some(true),
        "closed AT-SPI value"
    );
}

#[test]
fn a_pause_or_reopening_the_list_starts_another_search() {
    let mut host = window(Mode::Dark);
    open(&mut host);
    host.event(Event::Text("ü".into()));
    host.run();
    assert!(
        host.get_by_role_and_label(Role::ListBoxOption, "Übergang")
            .is_focused(),
        "first match"
    );
    host.run_steps(usize::from(FRAMES_PER_SECOND) + 1);
    host.event(Event::Text("g".into()));
    host.run();
    assert!(
        host.get_by_role_and_label(Role::ListBoxOption, CURRENT)
            .is_focused(),
        "fresh search after pause"
    );
    host.key_press(Key::Escape);
    host.run();
    host.key_press(Key::Enter);
    host.run();
    host.event(Event::Text("übers".into()));
    host.run();
    assert!(
        host.get_by_role_and_label(Role::ListBoxOption, LONG)
            .is_focused(),
        "fresh search skips disabled item"
    );
}
