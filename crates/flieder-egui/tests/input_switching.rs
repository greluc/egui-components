//! A detached viewport completes its first press against the displayed target geometry.

use egui::accesskit::Role;
use egui::{
    Context, Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, TouchDeviceId, TouchId,
    TouchPhase, ViewportId,
};
use flieder_egui::design::{Capabilities, DensityPreference};
use flieder_egui::{Action, Density, Motion, appearance, first_presses};

const COMMANDS: [(&str, &str); 2] = [("open", "Open"), ("save", "Save")];

struct Frame {
    bounds: [Rect; 2],
    presses: [usize; 2],
}

fn draw(ctx: &Context, viewport: ViewportId, size: Density, events: Vec<Event>) -> Frame {
    let mut input = RawInput {
        viewport_id: viewport,
        events,
        ..RawInput::default()
    };
    if viewport != ViewportId::ROOT {
        input.viewports.entry(viewport).or_default().parent = Some(ViewportId::ROOT);
    }
    let mut frame = Frame {
        bounds: [Rect::NOTHING; 2],
        presses: [0; 2],
    };
    let mut output = ctx.run_ui(input, |ui| {
        assert_eq!(ui.ctx().viewport_id(), viewport, "input destination");
        appearance::layout(ui.style_mut(), size, Motion::Reduced);
        let buttons =
            COMMANDS.map(|(key, name)| ui.add(Action::new(Id::unique((viewport, key)), name)));
        for (total, response) in frame.presses.iter_mut().zip(&buttons) {
            *total += first_presses(ui, response);
        }
        frame.bounds = buttons.map(|button| button.interact_rect);
    });
    output.textures_delta.clear();
    let update = output.platform_output.accesskit_update;
    for (_, name) in COMMANDS {
        assert!(
            update
                .as_ref()
                .is_some_and(|tree| tree.nodes.iter().any(|(_, node)| {
                    node.role() == Role::Button && node.label() == Some(name)
                })),
            "{name} accessible at {size:?} in {viewport:?}"
        );
    }
    frame
}

fn contact(pos: Pos2, phase: TouchPhase) -> Vec<Event> {
    vec![
        Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        },
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: phase == TouchPhase::Start,
            modifiers: Modifiers::NONE,
        },
    ]
}

#[test]
fn the_first_touch_hits_the_visible_command_before_the_next_layout() {
    let ctx = Context::default();
    ctx.set_embed_viewports(false);
    ctx.enable_accesskit();
    let child = ViewportId(Id::unique("detached"));
    let saved = DensityPreference::Compact;
    let displayed = saved.resolve(Capabilities::Precise, Density::Comfortable);
    let next = saved.resolve(Capabilities::Touch, Density::Comfortable);
    let main = draw(&ctx, ViewportId::ROOT, displayed, Vec::new());
    let before = draw(&ctx, child, displayed, Vec::new());
    let [first, second] = before.bounds;
    assert_eq!(
        [first.height(), second.top() - first.bottom()],
        [32.0, 6.0],
        "compact targets"
    );
    let pos = second.center_top() + egui::vec2(0.0, 2.0);
    let down = draw(&ctx, child, displayed, contact(pos, TouchPhase::Start));
    assert_eq!(down.bounds, before.bounds, "last visible layout");
    assert_eq!(down.presses, [0, 1], "the second command owns the contact");
    let after = draw(&ctx, child, next, contact(pos, TouchPhase::End));
    let [first, second] = after.bounds;
    assert_eq!(
        [first.height(), second.top() - first.bottom()],
        [48.0, 12.0],
        "next touch layout"
    );
    assert!(
        first.contains(pos),
        "the larger first command now covers the contact"
    );
    assert_eq!(
        after.presses,
        [0, 0],
        "release cannot activate a different target"
    );
    let other = draw(&ctx, ViewportId::ROOT, displayed, Vec::new());
    assert_eq!(
        main.bounds, other.bounds,
        "the host can update views independently"
    );
    assert_eq!(other.presses, [0, 0], "no duplicate in the main view");
}
