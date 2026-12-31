# Shared workspaces

[Design D](../adr/0012-design-d.md) applies to all products. Start with
the public preset and the existing [host setup](../hosting.md). Use the
host's preferred locale, capabilities, text scale, motion and mode.
The [interactive desktop example](../../crates/flieder-egui-integrations/examples/workspaces/main.rs)
uses local sample data. Run it from the workspace root.

```powershell
cargo run --locked -p flieder-egui-integrations --features studio --example workspaces
```

The desktop gallery opens in German with Comfortable controls. A touch
release confirms direct input for the next layout. On a confirmed hybrid
device, **Ansicht → Touch-Bedienung** (**View → Touch controls**) switches
between desktop and touch. The option is unavailable without touch and
fixed on while touch is the only known input. Without a platform monitor
the example clears its device observations on focus loss. The menu also
switches languages and cycles through the four colour modes.
The example has no connection to equipment. Commands that would
write or send data only display a message. The [web workspace](../../web/workspace.html)
uses the same roles with native HTML controls and a separate application
script. A normal primary button uses `<button class="primary">` inside
`.flieder`. Load [one token sheet and the component styles](../../web/README.md).

## Compose the desktop

Place the product identity, task navigation and project status on one
header when the measured content fits. Keep the product's own mark in
the host. A compact header can move navigation to its own row. Never
take space from protected targets to fit another workspace.

For a fixed page, centre `workspace::body` within 1,800 points. Pass localised category and
title strings to `workspace::headline`. Give the right group its measured
width so commands move below the title in narrow windows. The title and
detail heading start at 36 and 30 points and respect the user's text scale.
Keep 20 points between the main pane and inspector. The inspector normally
takes 340–456 points, with 24 points inside its top rule. Allow a larger
minimum at large text sizes. Keep narrow details reachable and reversible.

For a catalogue, share the same search, filters, stable item key and
selection across **Pictures**, **Table** and **Data sheet**. Use
`workspace::card` for the image and a descriptive accessible name.
Keep secondary actions, including a favourite toggle, separately named
and independently operable. When a selection opens narrow details, call
`Details::select(Pane::Inspector)` after drawing the list. Return to the
same item. Show the empty state when filtering removes every match.

## Budget space for a list

Before `body`, call `workspace::measure_headline(ui, category, title, &actions)`
using the current style and the actual translated `Action` values. Subtract
`height` once from the remaining height. It includes the body inset, title,
wrapped actions and the gap to the first content row. Reserve any warning
or preview separately. Pass `reserved` to `headline` and add the same actions
in the same order. Recompute on font, language, width or density changes.
Arbitrary host widgets still need their own measurement.

Keep one `Details` instance per list. Pass the translations for
`Message::ShowDetails` and `Message::BackToList` to `Details::show`.
Use `set_inspector_enabled(false)` when the selection is empty. This
disables the narrow route. A wide inspector can still explain the empty
state. Use stable IDs for the row, the inner list and any enclosing scroll
area. Opening narrow details reveals the return command. Enter returns
focus to the opener and restores its position in the viewport. For a
`Collection`, keep the same view state and object keys. The collection
receives keyboard focus and its active row or cell anchors the scroll
position, even if the inspector changed the height of the workspace.
Arrow keys continue from that item. If the opener disappears, focus
returns to the enabled details command.

### Open details below a filter

`InspectorPlacement::Reveal` keeps a visible return command in place.
For a preview below several rows of tools, set the placement on the
view's `Details` instance before calling `show`.

```rust
use flieder_egui::workspace::{Details, InspectorPlacement};

let mut details = Details::default();
details.set_inspector_placement(InspectorPlacement::Top);
```

With `Top`, opening the narrow inspector moves the focus ring of the
return command to the top of the enclosing scroll area, as far as the
scroll range allows. The row action and the built-in details command
use the same rule. Call `select(Pane::Inspector)` only when the user
opens a row. Subsequent scrolling belongs to the reader. Remove any
extra scroll request for the same transition. Enter on the return
command restores the originating row and scroll positions. Wide
two-pane layouts keep their positions.

## Give a dock the full window

In each main or detached viewport, reserve protected controls and any
ordinary header first. Use `workspace::dock_area` directly in the remaining
space. It clips its contents, exposes a named AccessKit group and uses all
available width and height, including space beyond 1,800 points. Keep
scrolling inside individual panes. Treat the inspector as another movable
pane. The page gutter, fixed inspector column and outer scroll view do not
apply to a dock.

With the `tiles` feature, keep one `egui_tiles` 0.19 tree per window.
This example delegates divider dragging to the tree. Use `tiles::hosted`
when the host supplies separators, for example `responsive::Split` with
keyboard control. Do not install two draggable separators in one gap.

```rust
use egui::{Id, Ui, WidgetText};
use egui_tiles::{TileId, Tree, UiResponse};
use flieder_egui::tiles::{self, PanelLayout};
use flieder_egui::workspace;

fn dock<P>(
    ui: &mut Ui,
    tree: &mut Tree<P>,
    name: &str,
    layout: PanelLayout,
    title: impl FnMut(&P) -> WidgetText,
    render: impl FnMut(&mut Ui, TileId, &mut P) -> UiResponse,
) {
    let area: Id = tree.id().with("dock");
    let mut behaviour = tiles::resizable(layout, title, render);
    workspace::dock_area(ui, area, name, |ui| tree.ui(&mut behaviour, ui));
}
```

Give each tree a window-specific ID. In the render callback, draw one
`Bar::panel_tabs_with` and a named `navigation::tab_panel`. Measure the
menu with the current font and density. Lay out the content after the
[whole panel header](navigation.md#space-for-the-panel-menu) so a second
row in Touch leaves the first control reachable. For a
[table in a narrow pane](collections.md#tables-in-narrow-panes), retain
the same table ID, columns and state as the divider moves.

Answer `Event::Drag` with `UiResponse::DragStarted` for the dragged pane.
Keep drop previews local. Use `Stroke::NONE` on an external drag.
Offer keyboard and menu commands for resizing, moving, detaching and
reattaching. The host owns window creation, target choice, F6 routing,
object keys, selection, drafts and layout persistence. Move the same
pane model, activate it in the destination and request focus after
creating its controls. Tree-local tile IDs can change during transfer.
See the [two-window exercise](../../crates/flieder-egui/tests/dock_windows.rs)
and [separator exercise](../../crates/flieder-egui/tests/tiles.rs).

## Fit a short pane

Use `workspace::panel_viewport` inside the render callback for one tile
when its controls can exceed the available height. Keep the whole tree
in `workspace::dock_area` and protected controls outside that area.
Give each pane a stable ID within its window and a localised name.
Put the [panel tabs and menu](navigation.md#space-for-the-panel-menu)
and the selected tab panel in the same closure. Let content flow from
the measured header. Keep the same IDs when a divider moves.

```rust
use egui::{Id, Ui};
use flieder_egui::navigation::{self, Bar, Event, Item};
use flieder_egui::{Action, workspace};

fn pane(ui: &mut Ui, id: Id, titles: &[Item<'_, u8>], active: u8,
        content: impl FnOnce(&mut Ui)) -> (Option<Event<u8>>, bool) {
    workspace::panel_viewport(ui, id, "Inspector", |ui| {
        let menu = Action::flat(id.with("menu"), "…").accessible_name("Panel actions");
        let (event, opened) = Bar::new(id.with("tabs"), "Views", titles)
            .panel_tabs_with(ui, active, menu.width(ui), |ui| ui.add(menu).clicked());
        navigation::tab_panel(ui, id.with(("panel", active)), "Properties", content);
        (event, opened)
    })
}
```

With a 48-point touch menu, a pane 96 points wide needs 108 points of
height for both header rows and 168 to include the first 48-point field.
In a 96-point square, Tab and Shift+Tab bring the active tab, menu and
first control fully into view in either direction. A change of focus or
layout can reveal the target again. Manual scrolling keeps its position
while focus and layout stay unchanged. Sibling panes scroll independently.
The named group reports the intersection of the tile with its parent clip.
Keep an independently virtualised view such as a table at a bounded height.

The [short pane tests](../../crates/flieder-egui/tests/panel_viewport.rs)
use widths of 95, 96, 107 and 108 points at 150% and 200% in all four modes.

## Combine a mark, navigation and commands

Use `workspace::NavigationHeader` for ordinary workspace navigation.
Supply the product name as text. The optional host texture is decorative.
Give its displayed size in logical points and keep the texture alive in
the host. Omit `mark` for a text identity. Use an empty status when there
is no current message.

By default the mark and name use the current horizontal item spacing.
Set `mark_gap` in logical points when a brand needs a fixed gap across
densities. For example, a 32-point mark with an 8-point gap uses 40 points
of the row. The header measures both together and reserves neither when
the mark is absent or does not fit. Status and commands keep their usual
spacing.

```rust
use egui::load::SizedTexture;
use egui::{Id, Ui};
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::workspace::NavigationHeader;
use flieder_egui::Action;

fn header(ui: &mut Ui, current: &mut u8, mark: SizedTexture) -> bool {
    let items = [Item::tab(1, "Files"), Item::tab(2, "Revisions")];
    let tabs = Bar::new(Id::unique("views"), "Views", &items);
    let save = Action::new(Id::unique("save"), "Save");
    let (event, button) = NavigationHeader::new("Studio", "Local")
        .mark(mark)
        .mark_gap(8.0)
        .show(ui, tabs, *current, save.width(ui), |ui| ui.add(save));
    if let Some(Event::Select(next)) = event {
        *current = next;
    }
    button.clicked()
}
```

Pass the complete command width including internal gaps. The header measures
the [tab row](navigation.md#workspace-and-local-tabs) and moves it below the
other content if the combined row would overflow. An oversized mark yields
to the name. The host retains all labels, textures and command handling.
Use `workspace::header` for the project and context without a navigation
row. Reserve [protected actions](protected-surface.md) first. Leave them
outside this header and its command callback.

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
2. Use `Bar::tabs_width` before choosing whether `Bar::tabs` fits beside
   protected commands. After reserving all targets, `Strip::remaining`
   clips ordinary navigation to the free part of the header and disables
   it while a modal is active. The selected symbol and semibold caption
   have a three-point lower mark. Use `panel_tabs_with` for local views,
   with a tinted background, a three-point accent underline and space for
   the panel menu. Preserve focus and object keys through dragging,
   docking and detaching windows.
3. Put a search group first in `Toolbar`. Call `commands` with one
   `Priority::Primary` per task, then `finish` to reserve the actual height.
   Move occasional and destructive commands to the named overflow menu.
   Handle `Event::RequestConfirmation` separately. The [default role](../action-layout.md)
   is independent of colour, focus and activation.
4. Keep a `workspace::Details` instance per list. Its `show` callback receives
   `Pane::List` or `Pane::Inspector`. Retain the active object, drafts and
   selection in the application. Use stable IDs for `workspace::panel` so
   the sticky heading and scrollable body survive reflow. Inside
   `workspace::inspector` use `kicker`, `title`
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
| [Plan](../../crates/flieder-egui-integrations/evidence/workspaces/dark-0-1920-100.png) | Track selection, measurements and geometry |
| [Simulate](../../crates/flieder-egui-integrations/evidence/workspaces/dark-1-1920-100.png) | Train selection, pause, timetable and stops |
| [Build](../../crates/flieder-egui-integrations/evidence/workspaces/dark-2-1920-100.png) | Parts, stock and progress |
| [Manage](../../crates/flieder-egui-integrations/evidence/workspaces/dark-3-1920-100.png) | Search, favourites, comparison, [table](../../crates/flieder-egui-integrations/evidence/workspaces/dark-3-1920-100-table.png) and [data sheet](../../crates/flieder-egui-integrations/evidence/workspaces/dark-3-1920-100-sheet.png) |
| [Operate](../../crates/flieder-egui-integrations/evidence/workspaces/dark-4-1920-100.png) | Control diagram, throttle, functions and separate stop targets |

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
