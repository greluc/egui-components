# Action rows, samples and drawing surfaces

## Default and primary actions

Use `Action::primary(id, caption, palette)` once per task. It pairs the
palette's action ink and surface for every enabled state. Add
`.default_button()` to the action that carries the AccessKit default role.
This also works on a neutral action. Keep one owner for Enter, respect a
focused editor and preserve the host's confirmation and shortcut policies.
A default role never grants permission to bypass confirmation. See the
[workspace examples](design/workspaces.md).

## Measure before placing

Create each `Action` with its final caption and a stable command ID. Measure
and draw in the same view and frame. The width includes the hit minimum,
the current font, the padding and any extra space for the outline. Add one
horizontal item gap between neighbours. Use `horizontal_wrapped` when the
whole row might be too wide. An action wider than the full row can wrap
its own caption. Measure again after a translation, scale or theme change.

```rust
use egui::Id;
use flieder_egui::Action;
use flieder_egui::design::Palette;

fn row(ui: &mut egui::Ui, palette: &Palette, save: &str, close: &str) {
    let save = Action::primary(Id::unique("save"), save, palette);
    let close = Action::new(Id::unique("close"), close);
    let width = save.width(ui) + ui.spacing().item_spacing.x + close.width(ui);
    let offset = (ui.available_width() - width).max(0.0);
    ui.horizontal_wrapped(|ui| {
        if offset > 0.0 {
            ui.add_space(offset);
        }
        ui.add(save);
        ui.add(close);
    });
}
```

A host with a central shortcut dispatcher can use
`let response = ui.add(action.shortcut(localised_keys));`. The shortcut is
announced through AccessKit. The host can call `response.request_focus()`
and handle either `response.clicked()` or its own shortcut event once.
`Action::command` still consumes the matching chord and returns activation.

## Set dimensions for a view

```rust
use egui::Id;
use flieder_egui::design::{ActionMetrics, Mode, Profile};
use flieder_egui::{Action, Motion, ViewTheme};

fn tools(ui: &mut egui::Ui, label: &str) {
    let profile = Profile::default().with_action_metrics(ActionMetrics::new(44, 16, 8));
    let view = ViewTheme::from_profile(profile, Mode::Dark, Motion::Reduced);
    view.scope(ui, Id::unique("tools"), |ui| {
        ui.add(Action::primary(Id::unique("apply"), label, &view.palette));
        ui.add(Action::toolbar(Id::unique("repeat"), label));
    });
}
```

The three arguments are the minimum height and the padding on each
horizontal and vertical side in logical points. The adapter limits padding
to egui's margin range. Larger text and touch targets take precedence.
`Profile::with_toolbar_metrics` sets the tool dimensions independently.
Omitting both keeps density defaults. Use `view.with_metrics(&profile)`
on an existing palette or file-based theme. Use `ViewTheme::scope` and
`ViewTheme::popup` to propagate per-role settings. `ViewTheme::apply`
sets the base egui style alone. The shared theme file format is unchanged.

## Show a passive example

Use distinct IDs for each combination of state and command. The sample
uses the current palette, including any system contrast colours. It
announces disabled controls and paints the requested state without
dispatching an action. Keep the real example outside the sample.

```rust
use egui::Id;
use flieder_egui::segmented::PreviewState;
use flieder_egui::{Action, inputs};

fn sample(ui: &mut egui::Ui, state: PreviewState, name: &str) {
    inputs::preview(ui, state, |ui| {
        ui.add(Action::toggle(Id::unique(("sample", state)), name, true));
    });
}
```

Pass `Rest`, `Hovered`, `Pressed`, `Focused` or `Disabled`. Keep the group
inside the same appearance scope as the live controls. Use the same
builder for ordinary, primary, destructive and unselected toggle samples.

## Keep actions within the available height

Pass the host's ordered slice of `Choice` values directly to
`dialog::form_at` or `dialog::decide`. Include `Choice::cancel` and call
the dialog again after dismissal to restore the opener. The decision
scrolls as a unit. A form keeps a fixed footer when a complete labelled
single-line field still fits. Otherwise the footer scrolls with the body.
Focus changes and resizing reveal the chosen target and its ring. Manual
scrolling leaves the keyboard focus in place. Reserve at least the
height of the tallest wrapped button plus focus clearance inside the
modal. Retain the host's validation, safe default and `Outcome` handling.
The [low-window tests](../crates/flieder-egui/tests/low_dialog.rs) show
both calls inside a protected workspace.

## Reserve a drawing surface

```rust
use egui::Id;
use flieder_egui::preview::{View, Viewport};

fn drawing(ui: &mut egui::Ui, name: &str, reset: &str) -> View {
    Viewport::new(Id::unique("drawing"), name)
        .canvas()
        .show(ui, reset, |_| {})
}
```

The default accessible role is `Group`. Choose `canvas()` for an
interactive drawing. Paint inside `view.visible` and take gestures only
from `view.response` so tools and the focus outline stay clear.
Handle `view.reset` once for either the reset action or Home while the
drawing has focus. The host owns the camera and its commands.

## Verification

The [geometry tests](../crates/flieder-egui/tests/action_layout.rs)
cover enabled and disabled actions and canvas focus in all four modes, three
densities, two languages and two window sizes at 100%, 150% and 200%.
They also check a right-aligned row at 125% and both sides of a wrap
boundary. The [feedback tests](../crates/flieder-egui/tests/action_feedback.rs)
check AccessKit, paint shapes, keyboard and pointer input. The tests
use synthetic data. Check actual translations, native screen readers,
print or device rendering and physical touch separately before adoption.
