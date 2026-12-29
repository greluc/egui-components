# Disabled commands in an open menu

By default, focus skips disabled items. Call `Bar::focus_disabled()` on
the group to include disabled commands, check boxes and radio items in
Up, Down, Home and End navigation. This also applies when opening a
submenu or a context menu. On the horizontal strip, focus still skips
disabled titles, tabs and toolbar buttons.

Choose how to explain a disabled command independently of the focus policy.
These methods need no optional feature.

| Method | Open menu | AccessKit description |
| --- | --- | --- |
| `disabled()` | Caption and optional shortcut | None |
| `disabled_with_reason(reason)` | Wrap the reason below the caption and shortcut. | The complete reason |
| `disabled_with_tooltip(reason)` | Show a tooltip on hover or focus. Offer a separate help button when the text cannot fit. | The complete reason, even with help closed |

Use the host's localised reason for both output paths. The tooltip keeps
the same row dimensions as `disabled()` and never takes focus. When the
pointer and focus are on different explained commands, the pointer takes
precedence. Moving both away or closing the menu removes the tooltip.
Enable `Bar::focus_disabled()` for keyboard access to the explanation.

The tooltip uses the current view's text size and colours. It wraps
beside, above or below the menu. A short viewport can make the command
list scroll to leave room for the explanation. When the complete reason
cannot fit alongside the menu, a separate `?` button appears beside the
command or below it in a very narrow column. Allow the caption to wrap.

## Read a long reason

Pass translated action names to `Bar::reason_actions(explain, dismiss)` on
the top-level bar and on each context menu. Child menus inherit both names.
The compact visible captions are `?` and `×`. They also serve as the
accessible names if the host omits the translations.

- Use F1 on the focused entry, tap or click `?`, or activate the help
  button through AccessKit. The disabled command remains inert.
- The open menu temporarily shows the full reason at the current text
  size. Its named scroll view starts at the top. Use Page Up, Page Down,
  Home, End, a wheel, a touch drag or assistive scroll actions.
- Tab and Shift+Tab move between the text and the fixed close button.
  Escape or `×` returns to the same entry. Up and Down continue from
  that entry. A context menu continues to return `ContextMenuOutcome::Open`.

Keep the opener and item keys stable. The menu borrows the current reason
each frame. An item without a reason gets no additional button.

```rust
use flieder_egui::navigation::Item;

fn unavailable_save<'a>(name: &'a str, key: egui::Key, reason: Option<&'a str>) -> Item<'a, u8> {
    let save = Item::command(2, name).access_key(key);
    reason.map_or_else(|| save.disabled(), |text| save.disabled_with_tooltip(text))
}
```

Include the result in the command slice for a title. Draw the title slice
with the host's translated action names.

```rust
let event = Bar::new(id, name, titles)
    .focus_disabled()
    .without_pointer_preselection()
    .reason_actions(explain, dismiss)
    .responsive_menu_bar(ui, space);
```

A disabled command accepts focus without exposing an AccessKit click
action. Enter, Space, a mnemonic, a pointer click and an assistive click
leave the menu open without dispatch. The host must also check command
availability when handling its own global shortcuts.

In Spurwerk #396, pass `MenuItem.obstacle.as_deref()` as the reason. In
#397 pass `None`. This mapping works for the commands in a context menu
as well. The tooltip option is available in 0.5.0. The scrollable
explanation and `reason_actions` require a build containing this change.

## Tooltip verification

The [tooltip tests](../../crates/flieder-egui/tests/reason_tooltip.rs)
check the menu bar and context menu with simulated pointer, keyboard and
AccessKit input. They inspect focus, the description, the tooltip label
and painted text on Windows with egui 0.38.1. The context cases use
German and British English, all four modes, reduced motion, 300% text
and 400 × 300 logical points at two pixels per point. They place the
menu at the four corners, in the centre and at two off-centre positions.

```powershell
cargo test --locked -p flieder-egui --test reason_tooltip
cargo test --locked -p flieder-egui --features noto-sans --test reason_tooltip
```

The [reader tests](../../crates/flieder-egui/tests/reason_tooltip/reader.rs)
combine short and long reasons in one menu. They check the first and last
lines, the separate close target, touch scrolling, keyboard and assistive
activation, and the original command's node ID after both dismissal paths.

These headless checks use egui's default fonts and the optional Noto Sans
faces respectively. They do not measure screen reader speech or native
window behaviour.

## Inline verification

The [public tests](../../crates/flieder-egui/tests/disabled_commands.rs)
check the default and optional policies, disabled semantics, focus and
dispatch. They inspect the painted caption, shortcut and wrapped reason
in all four modes. The registry package `flieder-egui = "=0.4.0"` rejects
the two new methods with E0599. The source checks therefore apply to the
work following that package.

The original `spwk-ui-kit` menu tests ran in isolated copies of both
Spurwerk revisions with their locked dependencies. The command was
`cargo test --locked --offline -p spwk-ui-kit --lib menu_bar::tests`.

| Revision | Original tests passed | Mapping for unavailable Save |
| --- | ---: | --- |
| #396 `76d7ee0c` | 10 | Pass `MenuItem.obstacle.as_deref()` as the reason. |
| #397 `50d6513c` | 9 | Pass `None` because this model omits the field. |

Two temporary test hosts used the corresponding `MenuItem`, `Kit::install`
and bundled German and British English catalogues with egui 0.38.1 and
the Flieder source. Both used `disabled_with_reason`. Each passed all
16 combinations of the two languages, four Flieder modes and 100% and
300% text at 400 × 300 logical points and two pixels per point.

Open File with F10 and Up to reach Save. Move up to Open and down to
Save. Try Enter, Space, S, Alt+S, a mouse click, a touch tap and an
AccessKit click. After each attempt, Save retained focus, the menu
stayed open and the host received no event. For #396, the complete
`obstacle-read-only` text appeared inside the row and its clip and
matched the description. For #397, the description was absent.
Moving down to Open and pressing Enter dispatched that command once.

These were synthetic inputs and egui paint checks. The product
workspaces and lockfiles were unchanged. Native screen reader speech
and physical touch delivery need separate checks.
