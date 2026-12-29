//! Magnifier bounds and scroll targets in a host-drawn form.
use egui::accesskit::{Role, Toggled};
use egui::{Id, Key, Modifiers, Rect, ScrollArea, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Choice, Choices, Setting, ShortcutField};
use flieder_egui::{Field, ViewTheme};

const ITEMS: [Choice<'static, u8>; 2] = [
    Choice::new(1, "A choice with a long wrapping caption"),
    Choice::new(2, "Next"),
];

#[test]
fn radio_bounds_include_caption_and_children() {
    for wrapped in [true, false] {
        let host = Harness::builder()
            .with_size(egui::vec2(180.0, 360.0))
            .build_ui(|ui| {
                let group = Choices::new(
                    Id::unique("tools"),
                    "A heading with a long wrapping label",
                    &ITEMS,
                );
                let _picked = if wrapped {
                    group.radio_wrapped(ui, 1)
                } else {
                    group.radio(ui, 1)
                };
            });
        let group = host.get_by_role(Role::RadioGroup);
        assert!(
            group.accesskit_node().data().bounds().is_some(),
            "explicit group bounds"
        );
        let bounds = group.rect();
        assert!(
            Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(180.0, 360.0)).contains_rect(bounds),
            "in panel"
        );
        assert!(
            group
                .query_all_by_role(Role::RadioButton)
                .all(|node| bounds.contains_rect(node.rect())),
            "contains options"
        );
        assert!(
            bounds.top()
                < group
                    .get_by_role_and_label(Role::RadioButton, "Next")
                    .rect()
                    .top(),
            "caption and options"
        );
    }
}

#[derive(Default)]
struct Host {
    query: String,
    long: bool,
    focus: Option<Rect>,
    viewport: Option<Rect>,
}

fn form(ui: &mut Ui, host: &mut Host) {
    ui.style_mut().override_font_id = Some(egui::FontId::proportional(2.25 * 16.0));
    host.focus = None;
    let scroll = ScrollArea::vertical().animated(false).show(ui, |ui| {
        ui.add_space(8.0);
        if host.long {
            ui.add_space(350.0);
        }
        let shortcut = ShortcutField::new(Id::unique("shortcut"), "Shortcut", "Record")
            .show_response(ui, "F8", Ok::<_, ()>);
        let search = Field::search_response(
            ui,
            Id::unique("search"),
            "Search",
            &mut host.query,
            "Clear",
            "No matches",
        );
        let combo =
            Choices::new(Id::unique("item"), "Choice", &ITEMS).combo_response(ui, Some(2), "—");
        let switch = Setting::new(Id::unique("switch"), "Enable").switch_response(ui, false);
        let check = Setting::new(Id::unique("check"), "Confirm").check_response(ui, Toggled::False);
        for response in [
            shortcut.response,
            search.response,
            combo.response,
            switch.response,
            check.response,
        ] {
            if response.has_focus() {
                let rect = ViewTheme::focus_rect(&response);
                ui.scroll_to_rect(rect, None);
                host.focus = Some(rect);
            }
        }
        ui.add_space(8.0);
    });
    host.viewport = Some(scroll.inner_rect);
}

#[test]
fn forward_and_reverse_tab_keep_the_whole_ring_visible() -> Result<(), &'static str> {
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(form, Host::default());
    for step in 0..9 {
        host.key_press_modifiers(
            if step < 5 {
                Modifiers::NONE
            } else {
                Modifiers::SHIFT
            },
            Key::Tab,
        );
        host.run();
        for long in [true, false] {
            host.state_mut().long = long;
            host.run();
            let rect = host.state().focus.ok_or("no focused input")?;
            let viewport = host.state().viewport.ok_or("no scroll viewport")?;
            assert!(
                viewport.y_range().contains(rect.top())
                    && viewport.y_range().contains(rect.bottom()),
                "step {step} {long}: {rect:?} in {:?}",
                host.state().viewport
            );
        }
    }
    Ok(())
}
