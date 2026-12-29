//! Layout thresholds and independent split targets.
use egui::{Id, Key, accesskit::Role, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use flieder_egui::{
    Action,
    responsive::{Axis, Split, Toolbar},
};

#[test]
fn wrap_is_measured_in_the_current_pass() {
    let mut host = Harness::builder().build_ui_state(
        |ui, state: &mut (f32, usize)| {
            ui.set_width(state.0 + ui.spacing().item_spacing.x);
            let mut bar = Toolbar::new(ui, Id::unique("tools"));
            for n in 0..2 {
                bar.group(Id::unique(n), 100.0, |ui| {
                    ui.add(Action::toolbar(
                        Id::unique(("tool", n)),
                        if n == 0 { "One" } else { "Two" },
                    ));
                });
            }
            let layout = bar.finish();
            assert!(
                layout.bounds.height() > 0.0 && layout.remaining >= 0.0,
                "reserved"
            );
            state.1 = layout.rows;
        },
        (200.0, 0),
    );
    assert_eq!(host.state().1, 1, "exact fit");
    host.get_by_label("Two").focus();
    host.run();
    host.state_mut().0 = 199.0;
    host.run();
    assert_eq!(host.state().1, 2, "one point too narrow");
    assert!(host.get_by_label("Two").is_focused(), "stable focus");
    host.state_mut().0 = 200.0;
    host.run();
    assert_eq!(host.state().1, 1, "reclaim row");
}
#[test]
fn nested_splits_accept_keyboard() {
    let mut host = Harness::builder()
        .with_size(vec2(640.0, 400.0))
        .build_ui_state(
            |ui, share: &mut f32| {
                let left =
                    Split::new(Id::unique("x"), "Columns", Axis::Horizontal).minimum(80.0, 80.0);
                let region = ui.available_rect_before_wrap();
                let panes = left.show(ui, region, *share, |a, b| {
                    a.label("First");
                    Split::new(Id::unique("y"), "Rows", Axis::Vertical).show(
                        b,
                        b.available_rect_before_wrap(),
                        0.5,
                        |top, bottom| {
                            top.label("Upper");
                            bottom.label("Lower");
                        },
                    );
                });
                *share = panes.share;
                assert!(
                    panes.first.right() <= panes.handle.rect.left()
                        && panes.second.left() >= panes.handle.rect.right(),
                    "independent targets"
                );
            },
            0.5,
        );
    host.get_by_role_and_label(Role::Splitter, "Columns")
        .focus();
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    assert!(*host.state() > 0.5, "resize");
    assert!(
        host.get_by_role_and_label(Role::Splitter, "Rows")
            .accesskit_node()
            .data()
            .numeric_value()
            .is_some(),
        "position"
    );
}

#[test]
fn adjacent_rows_are_not_drag_handles() {
    use egui::{Event, Modifiers, PointerButton};
    for axis in [Axis::Horizontal, Axis::Vertical] {
        let mut host = Harness::builder()
            .with_size(vec2(640.0, 400.0))
            .build_ui_state(
                move |ui, state: &mut (f32, bool)| {
                    let split = Split::new(Id::unique("divider"), "Resize", axis).target(16.0);
                    let region = ui.available_rect_before_wrap();
                    let panes = split.show(ui, region, state.0, |ui, _| {
                        let response = ui.button("Row");
                        flieder_egui::ViewTheme::focus_inside(ui, &response);
                        response.clicked()
                    });
                    state.0 = panes.share;
                    state.1 |= panes.inner;
                },
                (0.5, false),
            );
        host.get_by_label("Row").click();
        host.run();
        assert!(host.state().1, "row click");
        let from = host.get_by_role(Role::Splitter).rect().center();
        let to = from + vec2(30.0, 30.0);
        let drag = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        host.event(Event::PointerMoved(from));
        host.run();
        host.event(drag(from, true));
        host.step();
        host.event(Event::PointerMoved(to));
        host.step();
        host.event(drag(to, false));
        host.run();
        assert!(host.state().0 > 0.5, "drag {axis:?}");
    }
}
