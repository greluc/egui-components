# Disabled commands in an open menu

By default, focus skips disabled items. Call `Bar::focus_disabled()` on
the group to include disabled commands, check boxes and radio items in
Up, Down, Home and End navigation. This also applies when opening a
submenu or a context menu. On the horizontal strip, focus still skips
disabled titles, tabs and toolbar buttons.

Use `Item::disabled_with_reason` when the host can explain the obstacle.
The menu wraps the localised explanation below the caption and shortcut.
AccessKit keeps the command's name, reports it as disabled and exposes
the explanation as its description. A host without an explanation can
use `Item::disabled()` with the same focus policy.

```rust
use flieder_egui::navigation::Item;

fn unavailable_save<'a>(name: &'a str, key: egui::Key, reason: Option<&'a str>) -> Item<'a, u8> {
    let save = Item::command(2, name).access_key(key);
    reason.map_or_else(|| save.disabled(), |text| save.disabled_with_reason(text))
}
```

Include the result in the command slice for a title. Pass the title
slice to `Bar::new(id, name, titles).focus_disabled().responsive_menu_bar(ui, space)`.
A disabled command accepts focus without exposing an AccessKit click
action. Enter, Space, a mnemonic, a pointer click and an assistive click
leave the menu open without dispatch. The host must also check command
availability when handling its own global shortcuts.

## Verification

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
the Flieder source. Both compiled the example above. Each passed all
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
