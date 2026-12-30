//! Checkboxes and switches share visible descriptions and keep the host's value.

use egui::accesskit::{Role, Toggled};
use egui::{Event, Id, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::Setting;

fn click_caption<State>(host: &mut Harness<'_, State>, label: &str) {
    let row = host.get_by_label(label).rect();
    let pos = row.right_center() - egui::vec2(4.0, 0.0);
    host.hover_at(pos);
    host.run();
    for pressed in [true, false] {
        host.input_mut().events.push(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        host.run();
    }
}

#[test]
fn the_hint_describes_the_box_without_replacing_its_label_or_mixed_state() {
    let hint = "Use the same value for all selected rows.";
    let mut host = Harness::new_ui_state(
        |ui, value: &mut Toggled| {
            let setting = Setting::new(Id::unique("rows"), "All rows")
                .with_hint((*value != Toggled::False).then_some(hint));
            if let Some(next) = setting.check(ui, *value) {
                *value = next.into();
            }
        },
        Toggled::Mixed,
    );
    host.key_press(Key::Tab);
    host.run();
    let check = host.get_by_role_and_label(Role::CheckBox, "All rows");
    assert!(check.is_focused(), "the box receives focus");
    assert_eq!(
        check.accesskit_node().toggled(),
        Some(Toggled::Mixed),
        "mixed state"
    );
    assert_eq!(
        check.accesskit_node().description().as_deref(),
        Some(hint),
        "description"
    );
    let help = host.get_by_role(Role::Label);
    assert_eq!(
        help.accesskit_node().value().as_deref(),
        Some(hint),
        "matching visible text"
    );
    assert!(
        help.rect().top() >= check.rect().bottom(),
        "visible hint below"
    );
    host.key_press(Key::Space);
    host.run();
    assert_eq!(*host.state(), Toggled::True, "Space selects all");
    click_caption(&mut host, "All rows");
    assert_eq!(
        *host.state(),
        Toggled::False,
        "clicking the label clears the box"
    );
    assert!(
        host.query_by_value(hint).is_none(),
        "remove the visible hint"
    );
    assert_eq!(
        host.get_by_label("All rows").accesskit_node().description(),
        None,
        "remove the description"
    );
}

#[test]
fn the_label_and_space_each_change_an_enabled_switch_once() {
    use flieder_egui::design::{Mode, metrics};
    use flieder_egui::{Density, Motion, appearance};

    for mode in Mode::ALL {
        let mut host = Harness::builder()
            .with_size(egui::vec2(320.0, 1100.0))
            .with_pixels_per_point(1.5)
            .build_ui_state(
                |ui, changes: &mut Vec<bool>| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    ui.style_mut().override_font_id =
                        Some(egui::FontId::proportional(3.0 * f32::from(metrics::BODY)));
                    let current = changes.last().copied().unwrap_or_default();
                    let setting = Setting::new(Id::unique("motion"), "Reduce motion")
                        .with_hint(Some("Changes take effect immediately."));
                    changes.extend(setting.switch(ui, current));
                    ui.add_enabled_ui(false, |ui| {
                        let locked = Setting::new(Id::unique("system"), "Follow the system")
                            .with_hint(Some("Controlled by the platform."));
                        changes.extend(locked.switch(ui, true));
                    });
                },
                Vec::new(),
            );
        host.key_press(Key::Tab);
        host.run();
        let motion = host.get_by_role_and_label(Role::Switch, "Reduce motion");
        assert!(motion.is_focused(), "switch receives focus");
        assert_eq!(
            motion.accesskit_node().toggled(),
            Some(Toggled::False),
            "off"
        );
        assert_eq!(
            motion.accesskit_node().description().as_deref(),
            Some("Changes take effect immediately."),
            "hint"
        );
        assert!(
            motion.rect().right() <= 320.0 && motion.rect().height() >= 48.0,
            "wrapped touch target"
        );
        host.key_press(Key::Space);
        host.run();
        assert_eq!(*host.state(), [true], "Space sends a single request");
        let motion = host.get_by_role_and_label(Role::Switch, "Reduce motion");
        assert_eq!(motion.accesskit_node().toggled(), Some(Toggled::True), "on");
        click_caption(&mut host, "Reduce motion");
        assert_eq!(
            *host.state(),
            [true, false],
            "the caption sends a single request"
        );
        let locked = host.get_by_role_and_label(Role::Switch, "Follow the system");
        assert!(
            locked.accesskit_node().is_disabled(),
            "system control is locked"
        );
        assert_eq!(
            locked.accesskit_node().description().as_deref(),
            Some("Controlled by the platform."),
            "disabled explanation"
        );
        locked.click_accesskit();
        host.run();
        click_caption(&mut host, "Follow the system");
        assert_eq!(*host.state(), [true, false], "no disabled dispatch");
    }
}

#[test]
fn an_active_switch_has_a_neutral_track_and_a_distinct_thumb() {
    use egui::Shape;
    use flieder_egui::design::{Density, Mode, Palette};
    use flieder_egui::{Motion, ViewTheme, appearance};

    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let theme = ViewTheme::new(palette, Density::Touch, Motion::Reduced);
        let host = Harness::new_ui(|ui| {
            theme.scope(ui, Id::unique("view"), |ui| {
                let _change = Setting::new(Id::unique("power"), "Light").switch(ui, true);
            });
        });
        let shapes = &host.output().shapes;
        let marker = palette.workspace().marker;
        assert!(shapes.iter().any(|clip|matches!(&clip.shape, Shape::Rect(track) if track.fill == appearance::colour(palette.selection))), "neutral track in {mode:?}");
        assert!(shapes.iter().any(|clip|matches!(&clip.shape, Shape::Circle(thumb) if thumb.fill == appearance::colour(marker))), "indicator in {mode:?}");
        assert!(
            marker.contrast(palette.selection) >= 3.0,
            "thumb against track in {mode:?}"
        );
    }
}
