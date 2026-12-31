# Navigation in egui

Use `flieder_egui::navigation` for the in-window menu bar, toolbars, tabs and
context menus. Each group borrows a localised name and a slice of items. Give
the group a viewport-unique `egui::Id` and every sibling a distinct key stable
across language, order, scale and density changes. Use unique command keys
for host dispatch across all submenus. The host owns the selected task, open
documents, permissions, command bindings, dock arrangement and persistence.

## Workspace and local tabs

Use `Bar::tabs` for the workspace. Its active title uses the heading family
at the control size and a three-point underline in `nav-marker`. Inactive
titles use secondary text. Install both text weights before measuring
with `Bar::tabs_width`.

`Item::tab(key, title)` centres the localised text across the full target.
With the optional `icons` feature, use `Item::tab(key, title).icon(icon)`
to add a [distinct outline for the task](../../icons/README.md#workspace-navigation).
A fully visible tab always shows its title. Without artwork the title
keeps the whole width, including when a texture cannot be rendered.
Measure again after changing the labels, artwork, font or density.

At either scroll edge, the visible part of a tab can show a shorter
title. A workspace tab with too little space for both an outline and
a readable prefix centres the complete outline when it fits. A text-only
tab uses a prefix and an ellipsis where possible. Hover shows the full
title. The [workspace edge tests](../../crates/flieder-egui/tests/workspace_tab_edges.rs)
exercise wheel and keyboard input with and without icons.

For a scrolling row, AccessKit exposes the clipped viewport on the
`TabList` and the complete target on each `Tab`. Use the intersection of
those rectangles to check visible pixels. Check the horizontal position
and its limits on the group. Scrolling the group or revealing a tab
preserves the selection. Arrow keys, Home and End move the selection
and bring the focused title into view. See the [geometry tests](../../crates/flieder-egui/tests/tab_geometry.rs).

A focused tab may scroll out of view when the user turns the wheel to
read a result. Preserve the active tab and the manual scroll position.
Move the strip back into view when keyboard focus changes, the available
space changes or layout moves the strip within its content. This also
works when the titles themselves scroll horizontally. Keep the same bar
ID and item keys and let the bar reveal the target. An unconditional
`scroll_to_me` on every frame would pull the user away from the results.
The [wheel and keyboard tests](../../crates/flieder-egui/tests/panel_tab_scroll.rs)
exercise both scroll directions and English and German titles.

Use `panel_tabs_with` for the row above a panel. A tinted selection
and a three-point underline in `marker` identify the active view. Dock,
Tiles and segmented view choices share that cue. Hover outlines survive
system themes with identical fills. The focus ring remains separate from
the selected edge.

Use the [tab dimensions](density.md#measure-once-per-layout) for both levels. At the
standard desktop density the workspace and panel faces measure 32 and 28
points respectively. Each reserves a 36-point target. Keep the whole
target available to the pointer, keyboard focus and assistive technology.

### Space for the panel menu

The bar paints one panel surface across the titles, gap and command slot.
A single divider runs below the last row, including a wrapped menu.
Leave the host background and rule out of this area. Use a named
`Action::flat` for the menu. Its resting state lets the panel show through.
Keep the focus ring and interaction feedback visible. The
[header tests](../../crates/flieder-egui/tests/panel_header.rs) cover
the shared surface and the menu states.

Pass the [measured menu width](#host-rendered-panel-tabs) to
`Bar::panel_tabs_with`. Only the titles scroll. On Compact and Comfortable
the gap can shrink to zero before the menu moves below the titles.
In Touch, one row needs at least 48 points for a tab, 12 points of clear
space and the measured menu width. If the parent clips the panel, the
bar uses the visible width. Allow enough space for each target on its own.

With a 48-point menu, widths of 95, 96 and 107 points put the menu on
the right of a second row, at least 12 points below the tabs. At 108
points both targets fit side by side. Wider menus move this threshold.
The [narrow panel tests](../../crates/flieder-egui/tests/narrow_panel_tabs.rs)
check taps in the gap, keyboard focus and dragging across sizes.
In [short panes](workspaces.md#fit-a-short-pane), let the whole header
scroll vertically with the first control inside the tile.

Shortened labels keep their full accessible name. `navigation::tab_panel`
reports its visible bounds and disabled state without adding a focus stop.
Fill the pane inside the callback when its whole surface belongs to the panel.

Align the end menu symbol with the panel captions. For a custom action,
use `ControlLayout::new(ui, ControlRole::PanelTab).surface(button.rect)`
to position the artwork inside the button.

## A group with a single task area

```rust
use egui::{Id, Ui};
use flieder_egui::navigation::{self, Bar, Event, Item};

fn views(ui: &mut Ui, current: &mut u8) -> Option<Event<u8>> {
    let actions = [Item::command(6, "Move panel")];
    let entries = [
        Item::tab(1, "Files"),
        Item::document(2, "Notes", "Close notes"),
        Item::tab(3, "History"),
        Item::tab(4, "Details"),
        Item::submenu(5, "Panel", &actions),
    ];
    let group = Bar::new(Id::unique("views"), "All panels", &entries);
    let event = group.tabs(ui, *current);
    if let Some(Event::Select(key)) = event {
        *current = key;
    }
    navigation::tab_panel(ui, Id::unique(("task", *current)), "Contents", |ui| {
        ui.label(format!("Panel {}", *current));
    });
    event
}
```

Supply translated strings from the host catalogue. Render only the selected
panel in this group. Retain the other panels' drafts and saved arrangement
in the application. Dispatch `Event::Activate` once. Handle `Event::Close`
through the application's normal document checks. Choose an available
neighbour when removing a selected document.

Apply the view theme before measuring. Allocate the group the space left
after safe insets and permanent controls. Keep safety actions separate
from the list of commands eligible for overflow. A workspace row scrolls horizontally
while each title fits individually and at least two adjacent titles fit
together. Moving focus or changing selection reveals the relevant tab.
In less space one labelled trigger shows the current task and
opens a scrollable list with the complete labels, commands and submenus.
The trigger elides long names to keep its arrow visible. It exposes the full
current name as its accessible value. Returning
to a wider layout restores the corresponding keyboard target.

## Leave a complete work target visible

Use `Bar::responsive_menu_bar` for in-window menus that must keep every
title in view or within horizontal reach. Pass the area after insets,
the combined height of fixed controls and status, and the minimum height
of the next task. Include gaps within the fixed area. The bar accounts
for the gap after its last row and the measured control height.

```rust
use egui::{Id, Ui};
use flieder_egui::navigation::{Bar, Event, Item, MenuSpace};

fn menu(ui: &mut Ui, items: &[Item<'_, u8>], title: &str,
        fixed: f32, first_target: f32) -> Option<Event<u8>> {
    let space = MenuSpace {
        available: ui.available_size(),
        fixed_height: fixed,
        content_height: first_target,
    };
    Bar::new(Id::unique("window.menu"), title, items).responsive_menu_bar(ui, space)
}
```

Idle menu titles are plain text on the header. Hover adds a surface and
an outline. An open title keeps a lower rule as focus enters its menu.
Keyboard focus has its own ring.

Whole titles wrap in order while all rows fit the budget. Otherwise one
scrollable row keeps the same names, font, targets and IDs. A single
title wider than the viewport can be panned. Keep at least one row,
the reserved area and one complete task target available in the window.
The host owns the native macOS menu and independent protected actions.

Up opens at the last focusable entry. Down opens at the first.
The default skips disabled entries. Use [`Bar::focus_disabled()`](disabled-commands.md)
to include disabled commands in the focus order. Independently,
`Item::disabled_with_reason` shows the host's localised explanation.
`Item::disabled_with_tooltip` keeps a separate [scrollable explanation](disabled-commands.md#read-a-long-reason)
available when the tooltip cannot fit. While reading, Tab switches between
the text and its close button. Escape returns to the command.
Left and Right cycle the open top-level menus. Nested menus take precedence.
Moving the pointer across titles switches an open menu. The closed bar
is one Tab stop in either direction. Left and Right move between titles.
In the command list, Tab and Shift+Tab close the menu and restore the invoker.
Escape backs out one level at a time. Leaving the bar returns focus to
the previous control, including after a pointer click or an access key.
Keep dispatch and global key registration in the application.

Forward explicit left Alt press and release events. A modifier flag on
its own cannot identify the key. Right Alt, AltGr, repeat, another key,
text, a pointer button, wheel input or loss of window focus cancels entry.
Alt plus a title's access key opens it once. Hosts without left Alt
events can offer F10. The [keyboard tests](../../crates/flieder-egui/tests/menu_keyboard.rs)
exercise all four entry routes with a text field and a scrolling bar.

The [small-window tests](../../crates/flieder-egui/tests/responsive_menu.rs)
use the German and English title sequences from Spurwerk #396 and #397.
They check the visible part of a 48-point task in a scrolling workspace,
12-point gaps, all four modes, 400 × 300 logical points at two pixels per
point, text up to 300%, fractional widths and resizing with a menu open.
They include synthetic touch, mouse, keyboard and AccessKit input.
The default `menu_bar`, tab and toolbar overflow trigger remains available.

## Open without selecting a command

By default, opening a menu focuses its first eligible command. For a
pointer or touch opening that waits for a deliberate choice, call
`Bar::without_pointer_preselection()` on each menu bar and context menu.
No optional feature is required.

- The title retains focus. Enter closes the menu. Moving the pointer
  to another title switches to it without selecting a command.
- Secondary click and long press focus the context menu itself. Enter
  leaves it open without activating the opener or any command.
- Down or Up enters at the first or last eligible item. A direct click
  or tap chooses a command. Escape returns to the opener.
- Keyboard and assistive opening keep the usual command focus.
  `focus_disabled()` and [tooltip reasons](disabled-commands.md)
  can be added independently.

`context_menu` recognises the source of the request. When supplying the
anchor yourself, use `context_menu_for` with `MenuPlace::Pointer(point)`
or `MenuPlace::Keyboard(rect)` from `flieder_egui::collections`.
Keep the opener and menu ID stable and pass `None` on subsequent frames.
The point-only methods treat an explicit point as a pointer request.

Context menus use the width of their translated commands and retain the
profile's minimum target height. Long menus scroll inside the window.
Scrolling with the pointer leaves keyboard focus on its command. Moving
focus brings the new command into view. The named AccessKit `Menu` exposes
the visible frame including its margins. Use that rectangle to test
placement even when some children are outside the scroll area. See the
[window edge tests](../../crates/flieder-egui/tests/menu_bounds.rs).
See the [table example](collection-selection.md#cell-navigation-and-row-names)
and [input tests](../../crates/flieder-egui/tests/pointer_menus.rs).

Windows comparisons used isolated exports of Spurwerk #396 (`c856b6ba`)
and #397 (`3c8d9be5`). They passed 19 and 11 original menu kit tests
respectively and ten application menu checks on #396. Both exports also
exercised the Flieder options with the host's catalogue and fonts in
German and British English, at 100% and 300% text with five bundled
themes and one personal profile. All 48 combinations passed. The #396
comparison included the localised Undo reason and a table menu. The
#397 model omitted the reason. All inputs were simulated.

## Commands and keys

Pass the same command keys to `Bar::menu_bar`, `Bar::toolbar` and
`Bar::context_menu`. Attach the context menu to the invoking control's
response each frame. Keep an alternative route to its commands in the
main menu. The host provides native system menus and dispatches global
shortcuts. `Item::shortcut` describes a binding using the host's platform
notation. Context menus omit shortcut text. Use `Item::access_key` for a
unique mnemonic in each menu. `Item::group_start` adds a single separator
inside the gap. `Item::check` and `Item::radio` expose host-owned state.
With the `icons` feature, `Item::icon` uses the common toolbar artwork
and retains the full name in the tooltip and overflow.

| Region | Keyboard |
| --- | --- |
| Menu bar | F10 or left Alt alone enters and leaves the bar. Left and Right move, Down or Enter opens a menu. |
| Menu | Up, Down, Home and End move. Right opens a submenu. Escape, Left or the touch control labelled with the parent name returns one level. A mnemonic activates its entry. |
| Context menu | Shift+F10 or the Menu key at the focused control. Secondary click, long press and the AccessKit ShowContextMenu action also open it. |
| Toolbar | One Tab stop. F6 focuses the region, Left and Right move between commands. |
| Tabs | Left and Right select the next enabled tab. Tab enters the panel. Delete requests closure of a document. |

When the application cycles multiple regions, handle F6 and Shift+F6 at
window level before drawing individual bars. Keep native platform commands
and their labels in the host.

## Allocate commands by priority

Use one `responsive::Toolbar` per task. Reserve the protected header and
safety surface before the toolbar. Draw a search editor or other persistent
group first with `group`. Pass the remaining commands to `commands` as one
named bar. Each group uses a stable ID. A separate localised name identifies
the trailing ellipsis and its popup.

```rust
use egui::{Id, Ui};
use flieder_egui::navigation::{Bar, Event, Item, Priority};
use flieder_egui::responsive::Toolbar;
use flieder_egui::{Field, SearchEvent};

fn tools(ui: &mut Ui, query: &mut String, count: &str)
    -> (Option<SearchEvent>, Option<Event<u8>>)
{
    let id = Id::unique("catalogue");
    let mut toolbar = Toolbar::new(ui, id);
    let search = toolbar.group(id.with("filter"), 272.0, |ui| {
        Field::search_with_results(ui, id.with("query"), "Find", query, "Clear", count)
    });
    let items = [
        Item::command(1, "Add").priority(Priority::Primary),
        Item::command(2, "Import").shortcut("Ctrl+I"),
        Item::command(3, "Export").priority(Priority::Occasional),
        Item::command(4, "Delete").priority(Priority::Destructive),
    ];
    let commands = Bar::new(id.with("commands"), "Catalogue", &items)
        .focus_disabled()
        .reason_actions("Explain", "Close");
    let request = toolbar.commands(commands, "More actions");
    let _layout = toolbar.finish();
    (search, request)
}
```

Measure the search group for the host's labels and text size. The example uses
a 272-point allowance. Commands start at the leading edge. A preceding
search group or the first `Item::group_start()` moves the following commands
to the trailing edge. The ellipsis always occupies the final slot.
If the remaining width cannot hold one full target,
the commands use the next row. Otherwise the toolbar reserves the menu target
when needed, keeps one primary action and places complete frequent commands
in source order. Additional primary candidates share the frequent priority.
Rare commands, destructive commands, submenus and commands with explanations
stay in the menu. Both placements preserve the same key, accessible label and
shortcut. Use a scoped `ViewTheme` for personal colour roles and metrics.

Handle `Event::RequestConfirmation(key)` by opening the host's confirmation
flow. Run the destructive command only after a positive result and a fresh
permission check. Keep accelerators on the same host route. The library
exposes shortcut text and the host registers its shortcut once. Standard
commands return `Event::Activate(key)`. Neither request changes product data.

The [priority tests](../../crates/flieder-egui/tests/command_priority.rs)
cover the trailing action, one primary, F6, arrow keys, Home and End, Tab,
Escape, disabled reasons with F1, AccessKit activation and resizing while
a command has focus. The [surface tests](../../crates/flieder-egui/tests/navigation_surfaces.rs)
cover the menu and tab marks, system hover outlines and selection in narrow
workspaces.

## Evidence and limits

The [public API tests](../../crates/flieder-egui/tests/navigation.rs) use
egui_kittest and synthetic text on Windows. They inspect AccessKit nodes,
input, focus, layout and egui paint shapes. They cover four tabs and a menu,
a fractional width below 96 points, touch targets of 48 points with 12-point
gaps, and a 400 by 300 point viewport at twice the pixel density. The tests
use egui's default fonts. Verify the application's actual fonts, clipping,
native focus order, platform menu integration and reader announcements on
the target devices before adoption.

## Host-rendered panel tabs

Use `Bar::panel_tabs` inside the render callback of
[`tiles::hosted`](integrations.md) when the window owns its tab order.
Enable `tiles` to use that adapter. The title row itself only needs
`flieder-egui`. Supply `Item::tab` with a stable host key and the full
translated title. The row scrolls horizontally when the titles exceed
its width. The view retains the same tab IDs as it changes size.

At either scroll edge, only the visible part of a panel tab carries its
caption. A shortened title keeps a readable prefix and an ellipsis when
both fit. A sliver that cannot hold a complete glyph shows only the tab
surface. Hover for the full title. AccessKit keeps the original title and
the full target. Focusing or selecting a tab brings the target into view
without changing the menu position.

Prefer `panel_tabs_with` when the panel has an actions menu. Measure
the trailing control first so that scrolling only affects the titles.

```rust
use egui::{Id, Ui};
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::Action;

fn header(ui: &mut Ui, active: u8, titles: &[Item<'_, u8>],
          commands: &[Item<'_, u8>]) -> (Option<Event<u8>>, Option<Event<u8>>) {
    let id = Id::unique("inspector");
    let more = Action::flat(id.with("more"), "…").accessible_name("Panel actions");
    let width = more.width(ui);
    Bar::new(id.with("panels"), "Details", titles)
        .panel_tabs_with(ui, active, width, |ui| {
            let opener = ui.add(more);
            let request = opener.clicked().then_some(opener.rect.left_bottom());
            Bar::new(id.with("menu"), "Panel actions", commands)
                .context_menu_at(ui, &opener, request)
        })
}
```

Consume F6 and Shift+F6 at window level. When the destination is this
group, call `bar.focus_item(ui, active)` immediately before drawing
`bar.panel_tabs(ui, active)`. Route `Event::Select` through the host's
existing activation logic. A separate `Event::Drag(key)` identifies
the dragged tab, which can differ from the active pane. Before calling
`tree.ui`, map each pane key to `tile_id.egui_id(tree.id())`. Set the
matching ID with `ui.set_dragged_id` on a drag request. Only use
`UiResponse::DragStarted` when dragging the rendered pane itself.

The host still owns release outside the viewport, cancellation, window
placement, focus order, restoring the arrangement and a keyboard route to
move panels. Keep its separator and drop-preview policy. There is no
additional dock tree or window manager.

The [panel tests](../../crates/flieder-egui/tests/panel_tabs.rs) exercise
a real tile tree with an initially inactive drag source and cancellation.
They check the selected tab, focus, AccessKit identity and visibility to
half a physical pixel at 1.25, 1.5, 1.75 and 2 pixels per point. Run
`cargo test --locked -p flieder-egui --features tiles --test panel_tabs --test tiles`.

### Workbench comparison

The isolated checks used [both pinned Spurwerk revisions](portable-acceptance.md#isolated-product-comparison)
on Windows with Rust 1.101.0. On each revision 21 original UI kit tests
and 18 original workbench and focus-cycle tests passed. Each comparison
rebuilt the product crates before switching exports. The two revisions
use identical package names and versions.

```powershell
cargo test --locked --offline -p spwk-ui-kit --lib -- panel_group::tests tabs::tests menu_bar::tests
cargo test --locked --offline -p spwk-ui --lib -- docking::focus_cycle::tests workbench::tests::docking
```

In separate copies, replace only the local `egui_tiles::Behavior` adapter
in `DockView` with `tiles::hosted`. Pass the same panel minimum, hairline
gap and selection stroke. Use `Stroke::NONE` outside the viewport.
Keep the host's `PanelGroup`, input mapping, F6 cycle, release handling
and window model. Repeat the workbench command. All 18 cases per revision
also passed this way, including drag, cancellation, release outside the
window, moving between groups, F6 and restoring an arrangement.

The workbench comparison exercises the adapter with the original host
headers. The Flieder panel tests exercise the opt-in replacement header.
See the [tile rendering comparison](tiles-comparison.md) for the
per-frame output and clipping checks.
The checks used simulated input and window descriptions. Physical monitor
moves and platform focus delivery still need native checks.

## Fixed dock groups

Enable the `dock` feature of `flieder-egui` for the
[dock integration](../../crates/flieder-egui/src/dock.rs). Call
`dock::show_fixed` with a host-owned `egui_dock::DockState`. Pass
distinct keys across the whole dock, a localised group name, the minimum
usable width of a pane, a title lookup and a drawing callback. Apply a
panel's own `ViewTheme::scope` and scroll controls in the callback.

The switcher stays available in every layout. Below 840 logical points
or when the measured panes cannot fit, only the selected task is drawn.
Changing tasks updates the active tab and focused leaf. Returning to the
wide view draws the same dock tree, including its split positions. The
adapter names otherwise unlabelled dock handles after their group. It
reserves the active target size around each split and keeps the visible
line thin. Use Shift and an arrow key to resize a focused split. The
[dock test](../../crates/flieder-egui/tests/responsive_dock.rs)
checks panel colours, focus, long names, task switching, hit areas and dock
paths. Check touch hardware separately.
