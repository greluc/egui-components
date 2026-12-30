# Shared workspaces

[Design F](../adr/0011-workspaces.md) applies to all products. Start with
the public preset and the existing [host setup](../hosting.md). Use the
host's preferred locale, capabilities, text scale, motion and mode.
The [interactive desktop example](../../crates/flieder-egui-integrations/examples/workspaces/main.rs)
uses local sample data. Run it from the workspace root.

```powershell
cargo run --locked -p flieder-egui-integrations --features studio --example workspaces
```

The desktop gallery opens in German with Comfortable controls. Choose
**Ansicht → Touch-Bedienung** (**View → Touch controls**) to simulate touch
input. Clear the check mark to return to the desktop size. The same menu
switches languages and cycles through the four colour modes.
The example has no connection to equipment. Commands that would
write or send data only display a message. The [web workspace](../../web/workspace.html)
uses the same roles with native HTML controls and a separate application
script. A normal primary button uses `<button class="primary">` inside
`.flieder`. Load [one token sheet and the component styles](../../web/README.md).

## Start with a preset

```rust
use egui::{Id, Ui};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::{Action, Density, Motion, ViewTheme, workspace};

fn sheet(ui: &mut Ui, mode: Mode, density: Density, motion: Motion,
         title: &str, save: &str) -> bool {
    let palette = Palette::brand(mode);
    let view = ViewTheme::new(palette, density, motion);
    let id = Id::unique("sheet");
    view.scope(ui, id, |ui| {
        let action = Action::primary(id.with("save"), save, &palette).default_button();
        workspace::header(ui, title, "", "", action.width(ui), |ui| {
            ui.add(action).clicked()
        })
    }).inner
}
```

Install fonts and appearance providers once. Retain the host's fallback
chain. For a saved file use `ViewTheme::from_file` with the same scope.
For a resolved profile use `ViewTheme::from_profile`. Apply the view to the
style before painting window chrome. Give each window a stable identity.
Use `workspace::colours(ui)` for custom locations within a scoped view.
See [personal themes](personal-themes.md) for role overrides and forced colours.

## Place commands and content

1. Keep the [menu](navigation.md) on the header surface. Pass actual
   remaining space to `Bar::responsive_menu_bar`. Keep reasons for disabled
   commands reachable, including their scrollable explanation and return.
   Group project, context and status with `workspace::header`. For protected
   controls use [a reserved surface](protected-surface.md), measure each
   target with `ControlLayout` and call `Strip::summary` only after all
   mandatory targets fit. Keep controls outside the work area's modal
   layer. A short caption retains the full accessible name.
2. Use `Bar::tabs` for the workspace. Its selected symbol and semibold
   caption have a three-point upper edge. Use `panel_tabs_with` for
   local views, with a two-point neutral edge and space for the panel
   menu. Focus remains independent of selection. Preserve the layout
   and object keys through dragging, docking and detaching windows.
3. Put a search group first in `Toolbar`. Call `commands` with one
   `Priority::Primary` per task, then `finish` to reserve the actual height.
   Move occasional and destructive commands to the named overflow menu.
   Handle `Event::RequestConfirmation` separately. The [default role](../action-layout.md)
   is independent of colour, focus and activation.
4. Keep a `workspace::Details` instance per list. Its `show` callback receives
   `Pane::List` or `Pane::Inspector`. Retain the active object, drafts and
   selection in the application. Use stable IDs for `workspace::panel` so
   the sticky heading and scrollable body survive reflow. Use `title`
   and `section` for aligned properties. For several records show a count,
   shared values and a localised mixed-value label.
5. Give focus, the current object, row selection and context target
   separate identities. Use [borrowed projections](collections.md) with
   both lookup directions for a frame. A selected row has a four-point
   leading marker and stronger identifier. Retain translated sort
   descriptions, cell focus and `selected_description`.
6. Use [shared form columns](../fields.md) and supply the active correction
   every frame. Let the field reveal its own outline and error. Pass
   `None` to `Number::read_only` for a missing measurement. Keep units
   in spoken values. Use `Slider::external_labels` and `length` for an
   external readout with [keyboard and pointer input](../tracks.md).
7. Label status and progress separately. Use the same tabular digits for
   values within each column. Draw diagrams on `workspace::diagram` with
   a name, clear labels, a legend and a standard text or table alternative.
   Place `workspace::diagram_caption` below the full-width plot. It wraps
   within the same 12-point horizontal inset as the panel commands.
   Resolve domain signals separately. A short colour transition takes
   120 ms. Reduced motion, urgent messages and protected actions are immediate.

## Walk through the examples

| Example | Check |
| --- | --- |
| [Plan](../../crates/flieder-egui-integrations/evidence/workspaces/dark-0-1280.png) | Track plan, layers, grouped tools, zoom, geometry and checks |
| [Simulate](../../crates/flieder-egui-integrations/evidence/workspaces/dark-1-1280.png) | Pause and resume, neutral rate selector, time grid, trains and stops |
| [Build](../../crates/flieder-egui-integrations/evidence/workspaces/dark-2-1280.png) | Location, print, primary export, stock and progress |
| [Manage](../../crates/flieder-egui-integrations/evidence/workspaces/dark-3-1280.png) | Search, add, import and overflow, keyboard selection, decoder and service |
| [Operate](../../crates/flieder-egui-integrations/evidence/workspaces/dark-4-1280.png) | Control diagram, messages, external throttle value, functions and separate stop targets |

For a reproducible snapshot set append `-- --evidence NEW_DIRECTORY`
to the command above. Include a fresh directory under the agent's task
folder. Compare the Comfortable desktop at 1920 × 1080 with 100% and
125% display scaling. The file names end in `-1920-100` and `-1920-125`.
Check Touch separately at 1280 × 900, 800 × 600 and 400 × 300. Both
sets cover all four modes. The protected controls follow the action
minimum of 36 points on the desktop, 32 in Compact and 48 in Touch.
Larger text can increase these targets. Check the five action states in Touch.
Open Details at medium width, then return to the
list and resize. Compare the same selected key and input after the change.
Repeat the [migration checks](verification.md#shared-workspaces) with real
host resources before replacing any existing references.
