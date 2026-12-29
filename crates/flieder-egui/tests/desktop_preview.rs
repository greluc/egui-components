//! Provider-neutral transport and preview controls.
use egui::{Id, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use flieder_egui::preview::{Playback, Transport, Viewport, clock};

#[test]
fn duration_and_commands() {
    assert_eq!(clock(3599), "59:59", "minutes");
    assert_eq!(clock(3600), "1:00:00", "hours");
    let mut host = Harness::builder().build_ui_state(
        |ui, action: &mut Option<Transport>| {
            let playback =
                Playback::new(Id::unique("media"), "Play", "Repeat")
                    .volume("Volume", 0.5, &|v| format!("{:.0} %", v * 100.0));
            if let Some(request) = playback.show(ui, false, false, None) {
                *action = Some(request);
            }
        },
        None,
    );
    host.get_by_label("Repeat").click();
    host.run();
    assert_eq!(*host.state(), Some(Transport::Repeat(true)), "loop");
}
#[test]
fn reserved_tools_are_outside_drag_region() {
    let mut host = Harness::builder()
        .with_size(vec2(640.0, 400.0))
        .build_ui_state(
            |ui, state: &mut (bool, bool)| {
                let view =
                    Viewport::new(Id::unique("preview"), "Preview").show(ui, "Reset", |ui| {
                        ui.label("Tools");
                    });
                assert!(
                    view.response.rect.intersect(view.tools).area() <= 0.0,
                    "non-overlapping"
                );
                state.0 |= view.reset;
                state.1 |= view.response.clicked() || view.response.dragged();
            },
            (false, false),
        );
    host.get_by_label("Reset").click();
    host.run();
    assert_eq!(*host.state(), (true, false), "no drag");
}
