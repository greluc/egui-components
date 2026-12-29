//! Short visible captions and stable, individually named controls.
use egui::accesskit::{Live, Role, Toggled};
use egui::{Id, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::inputs::{Scale, Slider};
use flieder_egui::{Action, status};

#[test]
fn short_captions_keep_individual_names() -> Result<(), Box<dyn std::error::Error>> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    let mut host = Harness::new_ui_state(
        move |ui, reverse: &mut bool| {
            let mut rows = [("Mira", 40.0, "6.3%"), ("Nova", 88.0, "100%")];
            if *reverse {
                rows.reverse();
            }
            for (name, value, text) in rows {
                let slider = Slider::new(Id::unique(name), "Lautstärke", scale);
                let name_label = format!("Lautstärke · {name}");
                let slider = slider.accessible_name(&name_label);
                if name == "Mira" {
                    let _intent = slider.show(ui, value, |_| text.to_owned());
                } else {
                    let _intent = slider.show_phased(ui, value, |_| text.to_owned());
                }
                status::show_named(
                    ui,
                    Id::unique(("state", name)),
                    "Getrennt",
                    &format!("Getrennt · {name}"),
                );
            }
        },
        false,
    );
    let status_id = host
        .get_by_role_and_label(Role::Status, "Getrennt · Mira")
        .accesskit_node()
        .id();
    for reverse in [false, true] {
        *host.state_mut() = reverse;
        host.run();
        for (name, value, text) in [("Mira", 40.0, "6.3%"), ("Nova", 88.0, "100%")] {
            let label = format!("Lautstärke · {name}");
            let slider = host.get_by_role_and_label(Role::Slider, &label);
            let node = slider.accesskit_node().data();
            assert_eq!(node.numeric_value(), Some(value), "host step");
            assert_eq!(node.value(), Some(text), "host readout");
            let label = format!("Getrennt · {name}");
            let status = host.get_by_role_and_label(Role::Status, &label);
            assert_eq!(
                status.accesskit_node().data().live(),
                Some(Live::Polite),
                "polite status"
            );
        }
        assert_eq!(
            host.get_by_role_and_label(Role::Status, "Getrennt · Mira")
                .accesskit_node()
                .id(),
            status_id,
            "same status"
        );
    }
    Ok(())
}

#[test]
fn live_toggle_stays_focused() {
    let mut host = Harness::new_ui_state(
        |ui, row: &mut (&str, bool)| {
            ui.add(Action::toggle(Id::unique("mode"), row.0, row.1).polite());
        },
        ("Off", false),
    );
    host.key_press(Key::Tab);
    for (name, on) in [("Off", false), ("On", true), ("Automatic", true)] {
        *host.state_mut() = (name, on);
        host.run();
        let button = host.get_by_role_and_label(Role::Button, name);
        assert!(button.is_focused(), "same button");
        assert_eq!(
            button.accesskit_node().data().live(),
            Some(Live::Polite),
            "polite opt-in"
        );
        assert_eq!(
            button.accesskit_node().toggled(),
            Some(Toggled::from(on)),
            "selected"
        );
    }
}
