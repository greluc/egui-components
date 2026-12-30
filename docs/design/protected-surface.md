# Host-controlled actions above a dialog

Use `protected_surface::show` once at the top of an untransformed viewport
for commands that the application must keep available during a decision
or preview. Keep ordinary controls and dialogs in the work callback.
The [ordinary activation helpers](../../crates/flieder-egui/src/activation.rs)
respect the modal layer. The reserved strip has a separate top layer and
its own clipping rectangle. Flieder dialogs opened from the work area
use the space below the strip.

## Protect a dock

Use `protected_surface::show_docked` for custom commands or
`protected_surface::docked_pair` for two measured captions. Both reserve
at least 48 points per target in each direction and honour larger
measured minima. Surrounding desktop controls retain their usual density.
A target below the minimum returns `Error::InvalidSize`. Keep the host's
fallback for insufficient space, missing targets and unavailable layers.
An initial sizing pass can report `Error::Unavailable`.

Place [the dock](workspaces.md#give-a-dock-the-full-window) inside the
work callback. Its panes own their scrolling. The fixed strip stays above
the modal layer and the dock stays below it. Use the ordinary `show`
or `pair` for a page with one scrolling task.

## Reserve a target

The host chooses the artwork, labels, shortcut and command policy. Use
a unique, viewport-wide ID for the strip and a distinct ID for each
target. Keep the ID stable across translations. Assign a different ID
when the meaning changes. Use `flieder-egui` with its default features.

```rust
use egui::{Align, Id, Layout, Painter, Response, Ui, Vec2};
use flieder_egui::protected_surface;

fn capture_view(
    ui: &mut Ui,
    id: Id,
    target: Vec2,
    name: &str,
    paint: impl FnOnce(&Painter, &Response),
    work: impl FnOnce(&mut Ui),
) -> Result<Response, protected_surface::Error> {
    protected_surface::show(
        ui,
        id,
        target.y,
        Layout::left_to_right(Align::Center),
        |strip| strip.button(id.with("pause"), target, name, Some("Shift+F8"), paint),
        work,
    )
}
```

Paint the visible caption and approved symbol inside `response.rect`.
The painter clips to that target. The strip provides a focus ring, an
AccessKit button, a full localised name and an optional shortcut description.
Supply the actual shortcut text for the current locale and input mapping.
The app decides what a press means and when to allow a release.

## Share a header with ordinary navigation

Measure all mandatory targets first. Reserve each with `Strip::button`.
Use `Strip::remaining` once for navigation only when the free width
accommodates the bar. Otherwise use a separate row in the work area.
The slot clips painting to its own bounds and disables ordinary widgets
during a modal. Return events from the slot and process the returned
`Option` in the host. Global shortcuts need their own modal guard.
Keep command dispatch and release logic outside the drawing callback.

Check protected ink and outlines against the actual painted backing.
The same colour can pass on `header` and fail on `panel`. A status
or theme accent cannot substitute for a host-approved stop signal.

## Keep two commands available

For two independent targets, call `protected_surface::pair` at the same
viewport boundary. Give each `Button` its full translation and optionally
one or two shorter translations. Each full name stays on its AccessKit node.
The host can reserve space alongside the text with `artwork(size)`.
Include the gap in the supplied width and paint inside the button bounds.

```rust
use egui::{Align2, Id, Response, Ui};
use flieder_egui::protected_surface::{self, Button};

fn recording_controls(
    ui: &mut Ui,
    id: Id,
    work: impl FnOnce(&mut Ui),
) -> Result<[Response; 2], protected_surface::Error> {
    let buttons = [
        Button::new(id.with("pause"), "Pause recording in the whole workspace")
            .alternatives("Pause capture", Some("Pause"))
            .shortcut("Shift+F8"),
        Button::new(id.with("resume"), "Resume recording in the whole workspace")
            .alternatives("Resume capture", Some("Play"))
            .shortcut("Shift+F9"),
    ];
    let ink = ui.visuals().text_color();
    protected_surface::pair(ui, id, buttons, |painter, response, text| {
        let pos = Align2::CENTER_CENTER.anchor_size(response.rect.center(), text.size()).min;
        painter.galley(pos, text, ink);
    }, work)
}
```

The pair measures captions at the current action font size. It tries
one row, starting with full wording and preferring the least shortening
needed across both commands. If no pair fits, it tries two rows.
The painter receives the measured text for each button. The response
order matches the input order across resizes. Keep both commands
independently addressable throughout the switch.

## Measure and handle failure

Measure both states with the current fonts and the widest translated
caption. Include space for artwork and padding. Use at least
`ControlLayout::new(ui, ControlRole::Action).minimum` for each target.
Supply the inner height in logical points. The strip adds three points
of focus clearance on each edge. Use a horizontal or vertical layout.
For several buttons allow for the style's spacing between them.
Keep at least one complete action height below the strip.

Blank names, non-finite sizes, undersized controls and clipped targets
produce errors. A disabled or hidden parent and an invisible sizing pass
report `Unavailable`. An early layout error can skip the work callback.
A later target error can occur after earlier buttons were painted.
Preflight all sizes, use only a complete successful result for input
geometry and discard stale bounds after a failure. Keep the independent
host input available during resizing, startup and unsupported layouts.

## Route input in the host

Use the returned ID, current rectangle and focus state in the host's
input handling. The shortcut property provides metadata only. The host
owns immediate activation, priority, repeat filtering, paired touch and
pointer events, focus, cancellation and release. Avoid also dispatching
a release click after handling a down event. Route independent shortcuts
before other controls can consume them. Account for repeated egui layout
passes when dispatching events.

If one touch also produces an emulated pointer down, count that pair
once. The simulated host matches one pointer per touch at the same
position within one input batch. Adapt this rule to the event identities
and timestamps supplied by the actual window system.

The [synthetic test](../../crates/flieder-egui/tests/protected_surface.rs)
opens a modal, checks the topmost target and its AccessKit semantics,
and feeds pointer, touch, keyboard and assistive events to a simulated
host. Ordinary actions stay blocked until dismissal. It also checks
clipping and recovery across four palettes. The [pair tests](../../crates/flieder-egui/tests/protected_pair.rs)
check independent assistive activation, caption selection and the
unchanged control font at 300% text scale. Run
`cargo test --locked -p flieder-egui --test protected_surface --test protected_pair --test workspace`.

The checks cover the egui viewport. Other native windows, application
overlays on the same top layer, platform shortcut delivery, screen readers,
device timing and any independent safety mechanism require separate host
verification. No hardware connection is involved.
