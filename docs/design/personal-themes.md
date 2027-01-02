# Personal themes in egui

All Flieder applications start with [design D](README.md). A person can
select a preset, edit an accent or install a pack. Keep theme identity
separate from mode, language, density, text scale and motion.
[Decision 0006](../adr/0006-personal-themes.md) sets the boundary between
shared controls and the application.

## Upgrade without losing a choice

| Stored state | Resolve on upgrade |
| --- | --- |
| No explicit choice, or a built-in profile that tracks the common default | Resolve `Theme::Violet.profile(density).palette(mode)` or `Palette::brand(mode)`. Update the factory definition in every supported mode. |
| A named preset or personal seed | Retain its identity. `Theme::Custom(Rgb::VIOLET)` remains a personal palette even when its seed equals the default preset's accent. |
| A saved pack, including a separate Dimmed profile | Preserve the key, original document, inherited data and any per-mode roles. A dark mode alone cannot identify the pack. |
| A temporary system override | Honour the reported colours. Restore the selected pack when the override ends, including in secondary windows. |

Retain the original value when a legacy settings file cannot distinguish
a choice from a factory value. Use the host's version and provenance data
to identify defaults. A colour match alone is insufficient. Converting
every preset to `Palette::new(mode, theme.accent())` discards its identity.

The common primary pair is `accent_fill` and `on_accent`. Design D uses
`#B2EC5E` behind `#152305` in Dark, `#40216D` behind white in Light and
`#3C1F66` behind white in high contrast. Personal palettes supply their own pair. Compare two saved
accents and the four factory modes in [Studio](integrations.md#reproduce-the-evidence).
Use the same [evaluation checkout](integrations.md#adoption) for all crates.

## Neutral status colours

A personal palette inherits the following status inks unless the host
supplies its own. Leave the brand palette and explicit pack colours intact.
Keep the localised message and the correction next to the relevant field.

| Personal mode | Error text | Success | Warning |
| --- | --- | --- | --- |
| Dark high contrast | `#FFC2DF` | `#BAFF00` | `#FFEEA6` |
| Light high contrast | `#70001E` | `#003C2B` | `#502D00` |

In neutral Light high contrast, `Palette::error_marker()` supplies coral
`#FF8C80` on opaque black `#000000` (9.31∶1). Use the pair together.

- Place a coral cross on a black disc beside a wrapping correction. Keep
  the text dark red. The disc follows the first line at the leading edge.
- Put the circled cross and short error label on the same black surface.
  Keep the label passive. Use a separate, underlined link for navigation.

Use `ViewTheme::scope` with the resolved palette. Explicit error colours
take precedence. Forced system colours override the entire treatment.
Hosts that set only the egui style get the marker on matching standard
neutral surfaces. Use the scoped theme for custom surfaces. Preserve
host-provided symbols. The marker adds no extra spoken label or tab stop.

The built-in error and success text inks have an Oklab distance of at
least 0.18 in all eight palettes. With simulated red–green deficiencies
the free dark red and green can still look similar. Check the symbol,
wording and text contrast together. The
[public tests](../../crates/flieder-design/tests/status_colours.rs)
also check the backed label and the dark status inks under full protan
and deutan simulation. See the [web equivalents](../../web/README.md#corrections-and-short-error-labels)
for the optional neutral CSS roles.

## Resolve and apply a choice

For the optional `theme-file` format see [loading local themes](../files.md).
The [portable document API](../portable-themes.md) keeps other
applications' data through edits. Retain the `ThemeDocument` in the
editor and pass `document.theme()` to `ViewTheme::from_file` for each view.
Keep a schema 1 copy for readers pinned to 0.3.0.
Check all stable IDs with `theme_picker::validate_packs` before installing
a catalogue. `DuplicatePack::key` identifies a collision. For a changing
list, `try_show_packs` checks before drawing. Use `ViewTheme::update` in
the host notification path to wake an idle viewport on a changed snapshot.
Apply [system settings](system.md) even when the colour mode stays fixed.

1. Keep the pack ID and original accent. Pass host keys and translated
   names to [`theme_picker::show_packs`](../../crates/flieder-egui/src/theme_picker.rs).
   Several packs can share a seed. If the chosen pack disappears, keep
   its key for recovery and display a suitable fallback. Use
   `theme_picker::show` for the four presets and one custom accent.
2. Keep a [`theme_editor::Draft`](../../crates/flieder-egui/src/theme_editor.rs)
   for each accent being edited. Preview `draft.preview()`. Invalid
   `#RRGGBB` input displays the saved theme and a localised correction.
   Persist `draft.saved()` on Apply or Reset. Cancel restores the saved
   theme. Reset selects the supplied default and leaves installed packs
   intact. For a pack preview keep the pending ID separate as well.
3. Resolve the whole pack and validate the pairs it paints. Use
   `Palette::validate` for common roles or `ControlColours::validate(&palette)`
   for both sets. Report the failing pair and its unrounded ratio to the
   host. Keep the last working appearance on a failed reload.
4. Install `appearance::install` once per context. Use `appearance::complete`
   for one palette, or [`ViewTheme::apply`](../../crates/flieder-egui/src/view_theme.rs)
   before creating the panels. Reapply on any change to resolved colours,
   density or motion, including a reload under the same ID. Leave keyboard
   focus, fonts and work in progress intact.
5. Call `theme.scope(ui, view_id, draw)` in each view. It paints the
   content's canvas and supplies the control roles. Use distinct stable
   IDs per view and per command. Use `theme.popup` for detached pop-ups.
   `dialog::preview` inherits the enclosing view. Pass the same theme to
   secondary windows. When using host-defined command sizes, create the
   view with `ViewTheme::from_profile` or copy the metrics into a file-based
   view with `with_metrics`.
6. For a trusted embedded document, apply [the common screen palette](integrations.md#reproduce-the-evidence)
   on load and on every change. The bridge exports the common roles and
   their derived layers. Additional host roles, print and forced system
   colours have separate contracts.

### Workspace layers

Resolve [`palette.workspace()`](../../crates/flieder-design/src/workspace_colours.rs)
for custom renderers. In egui use [`workspace::colours(ui)`](../../crates/flieder-egui/src/workspace/colours.rs)
inside the view's scope. An existing personal palette needs no extra file
keys. For a palette different from the factory palette, the header uses
`panel`, the plot uses `canvas`, and frames, dividers and grid lines use
`border`. Both selection and navigation markers use `accent`. Hover and press preserve the
personal primary pair. A view with `ControlColours` supplies its own
selection indicator and primary edge. Verify focus, hover and press
separately, especially under forced colours.

In the factory palette, the fine workspace lines are decorative. Keep
essential boundaries, diagrams, labels and data distinguishable on their
own. Keep status, signal and safety colours independent of the primary
action. Use the [protected surface](protected-surface.md) for commands
that must remain available during dialogs.

### Selection and focus

Keep `Palette::selection` readable with all ordinary text and status roles.
The text editor uses `accent` with `control` ink for marked text. A selected
row uses the table's selected fill or the pack's explicit item pair.
[`selection::row`](../../crates/flieder-egui/src/selection.rs) reserves a
four-point marker at the leading edge and applies selected ink. Emphasise
the identifier and expose selection through the interactive control.
Keep the focused cell visible independently of selection.
For an `egui_extras` row with `set_selected(true)`, call
`selection::selected_cell(ui)` inside each `row.col` closure before
drawing labels to apply pack-specific ink. Keep a visible non-colour cue
and check explicitly styled text on that fill.

`Action` uses the pack's primary edge, selected pair and two focus strokes.
`Field` draws both focus strokes. Reserve room for the two-point ring and
one-point gap. Check other native widgets and clipped edges separately.

## Spurwerk adapter

Resolve TOML, aliases, inheritance, warnings and safety fallback in
[Spurwerk](https://github.com/Spurwerk-HQ/Spurwerk/blob/edb699c39ed187fbf284f584a6e22070ce1453d2048eb20cacc92a01c943e410/docs/adr/0010-themes-as-token-based-theme-packs.md).
Map the resolved UI kit colours as follows. Keep Dimmed's ID even though
its mode is Dark. Composite translucent colours on their actual backgrounds
in the host before using an opaque mapping.

```rust
use flieder_egui::design::{ControlColours, ControlSurfaces, Focus, Mode, Palette, Rgb, Selection};
use flieder_egui::{Density, Motion, ViewTheme};
use spwk_theme::api::{ColourToken as Role, Mode as HostMode, Theme};

fn view(theme: &Theme, density: Density, motion: Motion) -> Option<ViewTheme> {
    let mode = match theme.mode() {
        HostMode::Light => Mode::Light,
        HostMode::Dark => Mode::Dark,
        HostMode::HighContrast if theme.is_light() => Mode::LightContrast,
        HostMode::HighContrast => Mode::DarkContrast,
    };
    let get = |role| {
        let c = theme.colour(role);
        (c.alpha == u8::MAX).then(|| Rgb::new(c.red, c.green, c.blue))
    };
    let mut p = Palette::new(mode, get(Role::AccentFill)?);
    p.canvas = get(Role::SurfacePanel)?;
    p.panel = get(Role::SurfaceRaised)?;
    p.control = get(Role::SurfaceSunken)?;
    p.selection = p.canvas;
    p.text = get(Role::TextPrimary)?;
    p.secondary = get(Role::TextSecondary)?;
    p.warning = get(Role::StatusWarningText)?;
    p.error = get(Role::StatusErrorText)?;
    p.success = get(Role::StatusSuccessText)?;
    p.border = get(Role::BorderControl)?;
    p.accent = get(Role::TextLink)?;
    p.accent_fill = get(Role::AccentFill)?;
    p.on_accent = get(Role::AccentOnFill)?;
    let controls = ControlColours::new(
        p.accent,
        get(Role::AccentEdge)?,
        Focus::new(get(Role::FocusRing)?, get(Role::FocusInner)?),
        Selection::new(
            get(Role::SelectionFill)?,
            get(Role::SelectionOnFill)?,
            get(Role::SelectionIndicator)?,
        ),
    )
    .with_surfaces(ControlSurfaces::new(
        p.panel,
        get(Role::SurfaceHover)?,
        get(Role::SurfacePressed)?,
    ));
    Some(ViewTheme::new(p, density, motion).with_controls(controls))
}

#[test]
fn shipped_themes() -> Result<(), Box<dyn std::error::Error>> {
    let dark = spwk_theme::api::default_theme()?;
    let others = spwk_theme::api::bundled_themes(&dark)?;
    for pack in [dark].into_iter().chain(others) {
        let v = view(pack.theme(), Density::Compact, Motion::Reduced)
            .ok_or("composite translucent colours before mapping")?;
        v.controls.ok_or("missing control roles")?.validate(&v.palette)?;
    }
    Ok(())
}
```

To repeat this check put the Rust block in an integration test in an
isolated consumer with `spwk-theme` and `flieder-egui` as dependencies.
Run `cargo test --locked shipped_themes`. For a window with a separate
workspace, map `SurfaceWindow` to `canvas` and `SurfacePanel` to both
`panel` and the common `selection` surface. Keep `SurfaceRaised` as the
resting button surface. Validate each mapping independently.

## Spurwerk acceptance

For design D, check both the planning and operating workspaces. Apply
`Palette::brand` to the four factory defaults. Keep the adapter above for
independently resolved packs. Verify same-ID reload, Dimmed restoration
after system contrast, inert stop and power targets above a dialog and
focus return to fields in narrow layouts. Review changed image references
before accepting them. See the [migration checks](verification.md).

### Historical pack comparison

The following ratios describe the two snapshots below. Recalculate them
against the current consumer and palette before adoption.

Two isolated Windows x64 trials used Rust 1.101.0, egui and egui_kittest
0.38.1, the development Flieder crates and Spurwerk's Noto Sans and Noto
Sans Mono. The first exported Spurwerk
`edb699c39ed187fbf284f584a6e22070ce1453d2048eb20cacc92a01c943e410`.
The second sampled work in progress on
`851076d6334e0e0493bea2b844978a8282ae3664956447aae5ed3c8f3cb7746b`
including local theme, catalogue and UI kit edits. Its 30-file source
manifest had SHA-256
`9dba2acef487f1f7aba97188a1a987733c004a8f1e5c30a869f8861f2d7eabeb`.
Repeat against the committed product revision at adoption.

Both mappings passed for all five packs. The table shows computed link
and edge contrast on `SurfacePanel`, rounded to three decimals for display.
Dimmed illustrates why a link and an outline can need different colours.

| Pack | First link | First edge | Working copy link | Working copy edge |
| --- | ---: | ---: | ---: | ---: |
| Dark | 13.597 | 3.900 | 6.107 | 6.107 |
| Light | 12.500 | 12.500 | 9.610 | 9.610 |
| Dimmed | 9.767 | 3.647 | 9.767 | 9.767 |
| High Contrast Dark | 21.000 | 21.000 | 8.909 | 8.909 |
| High Contrast Light | 13.291 | 13.291 | 9.610 | 9.610 |

Each snapshot passed 14 combined tests including the example above.

- Loaded the five bundled packs and a one-colour override derived from
  Dimmed. Reloaded it under the same ID, rejected malformed input,
  exercised ordinary warnings and checked the safety stop fallback.
  Print, project and inherited signal colours stayed separate.
- Checked named choices, keyboard and pointer input, AccessKit state,
  pop-up styles and painted focus and edge colours. The picker ran at
  320 and 800 points at 100%, 150% and 200%.
- Round-tripped `theme`, `light-theme`, `dark-theme` and `follows-system`.
  Reloaded settings and a changed pack from disk in a fresh host instance
  after cancelling another selection. Retained scale and reduced motion.
- Loaded 20 Fluent resources per language, formatted 1,524 message IDs
  in each of German and British English with two sets of numeric arguments,
  checked all shared labels and resolved de-AT → de-DE → en-GB.
- Applied two synthetic system palettes and four Windows contrast fixtures,
  then restored Dimmed. The first snapshot met the 7∶1 threshold for
  `hcblack`. In `hc1` the error colour scored 5.787∶1. The working copy
  also passed `hc1`. Both snapshots reported lower link contrast for
  `hc2` (6.450∶1) and `hcwhite` (6.939∶1). The latter's selected text
  reached 6.999∶1. Honour forced colours, keep the diagnostic and restore
  the saved pack when the override ends. Never round a failing pair up.

The original product suites ran separately with their own dependencies.
These were isolated comparisons of host data and controls. Before
adoption, check the installed application, actual system colours, native
speech, secondary windows, workbench, plan and panel choices, and inert
stop and power controls with their labels, symbols, patterns and input
paths. Keep safety decisions and file handling in Spurwerk.
