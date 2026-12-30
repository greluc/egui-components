use std::error::Error;

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::Mode;

use crate::{Gallery, native};

fn gallery(task: usize) -> Result<Harness<'static, Gallery>, Box<dyn Error>> {
    let mut model = Gallery::new(Mode::Dark)?;
    model.task = task;
    Ok(Harness::builder()
        .with_size([1920.0, 1080.0])
        .with_context_setup(native::install)
        .build_ui_state(|ui, app: &mut Gallery| app.show(ui), model))
}

#[test]
fn the_track_and_train_choices_drive_the_inspector() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(0)?;
    host.get_by_label("Gleis 3").click_accesskit();
    host.run();
    host.get_by_label("1 130 mm");
    host.get_by_label("Simulieren").click();
    host.run();
    host.get_by_label("G 82").click_accesskit();
    host.run();
    host.get_by_label("08:14");
    Ok(())
}

#[test]
fn selecting_only_shortages_recomputes_coverage() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(2)?;
    host.get_by_label("89 %");
    host.get_by_label("Nur Fehlbestand").click_accesskit();
    host.run();
    host.get_by_label("2 von 7 Positionen");
    assert!(
        host.query_by_label("55201").is_none(),
        "covered items omitted"
    );
    Ok(())
}

#[test]
fn navigation_and_selection_leave_the_guard_clear() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(0)?;
    for width in [1920., 1536., 1280., 800., 400.] {
        host.set_size(egui::vec2(width, 900.));
        host.run();
        let view = host.get_by_role_and_label(Role::MenuItem, "Ansicht").rect();
        let choice = host.get_by_label("Gleis 3").rect();
        let power = host.get_by_label("Strom aus").rect();
        let halt = host.get_by_label("Not-Halt").rect();
        assert!(
            view.is_positive() && !power.intersects(view) && !halt.intersects(view),
            "view menu at {width}"
        );
        assert!(
            choice.is_positive() && choice.right() <= width && choice.top() >= power.bottom(),
            "track selector at {width}"
        );
        if width >= 1536. {
            assert!(view.center().y < power.bottom(), "single desktop header");
        }
    }
    Ok(())
}

pub(super) fn tap(host: &mut Harness<'_, Gallery>) {
    for (phase, height) in [
        (egui::TouchPhase::Start, 36.0),
        (egui::TouchPhase::End, 48.0),
    ] {
        host.event(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos: egui::pos2(1.0, 1.0),
            force: None,
        });
        host.run();
        assert_eq!(
            host.get_by_label("Not-Halt").rect().height(),
            height,
            "phase {phase:?}"
        );
    }
}

#[test]
fn touch_desktop_keeps_all_workspace_titles_visible() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(0)?;
    host.set_size(egui::vec2(1280.0, 900.0));
    host.run();
    tap(&mut host);
    for (english, last, menu) in [(false, "Betreiben", "Ansicht"), (true, "Operate", "View")] {
        host.state_mut().english = english;
        host.run();
        let final_tab = host.get_by_role_and_label(Role::Tab, last).rect();
        let view = host.get_by_role_and_label(Role::MenuItem, menu).rect();
        assert!(
            final_tab.right() <= view.left(),
            "{final_tab:?} must fit before {view:?}"
        );
    }
    host.event(egui::Event::WindowFocused(false));
    host.run();
    host.event(egui::Event::WindowFocused(true));
    host.run();
    assert_eq!(
        host.state().size.density(),
        flieder_egui::Density::Comfortable
    );
    Ok(())
}

#[test]
fn comparison_keeps_emergency_stop_operable() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(3)?;
    for name in [
        "Vergleichen · 212 084-8",
        "Vergleichen · 103 113-7",
        "Vergleich (2)",
    ] {
        host.get_by_label(name).click_accesskit();
        host.run();
    }
    host.get_by_label("Schließen");
    host.get_by_label("224 mm");
    host.get_by_label("Not-Halt").click();
    host.run();
    assert!(
        host.state().paused,
        "modal must not consume the protected command"
    );
    Ok(())
}

#[test]
fn narrow_cards_open_the_returnable_record() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(3)?;
    host.set_size(egui::vec2(800., 720.));
    host.run();
    host.get_by_label("103 113-7").click_accesskit();
    host.run();
    host.get_by_label("224 mm");
    host.get_by_label("Zurück zur Liste").click_accesskit();
    host.run();
    host.get_by_label("103 113-7");
    Ok(())
}

#[test]
fn a_vehicle_selection_survives_view_and_locale_changes() -> Result<(), Box<dyn Error>> {
    let mut host = gallery(3)?;
    host.get_by_label("Fahrzeugbestand");
    host.get_by_label("103 113-7").click_accesskit();
    host.run();
    host.get_by_label("Tabelle").click_accesskit();
    host.run();
    host.get_by_label("224 mm");
    host.get_by_label("Datenblatt").click_accesskit();
    host.run();
    host.get_by_label("DCC 3");
    host.state_mut().english = true;
    host.run();
    host.get_by_label("224 mm");
    assert!(
        host.get_by_role_and_label(Role::Button, "Emergency stop")
            .rect()
            .is_positive(),
        "independent stop"
    );
    Ok(())
}
