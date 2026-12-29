# Personal themes in egui

[Decision 0006](../adr/0006-personal-themes.md) covers brand defaults,
personal accents and user-authored packs. The [host guide](../hosting.md#personal-themes)
describes the released APIs. The work below is planned. Keep existing
theme support when adopting the parts that already fit.

## What the next changes must solve

Two checks on Windows against [Flieder 0.2.0](https://github.com/greluc/flieder/tree/v0.2.0)
illustrate the gaps. Both used the public API without a native renderer.

- **A switch within one mode.** For each `Mode::ALL` entry, apply
  `appearance::brand`, then `apply` and `layout` with a validated Teal
  palette. Set the panel to `#121314` in dark modes and `#FAFAFA` in light
  modes before validation. The window and link changed. The table
  resize line and active IME underline kept the old accent. Grid stripes
  kept the old panel. The [adapter](../../crates/flieder-egui/src/appearance.rs)
  only sets those roles in the brand helper.
- **One accent cannot express every pack.** On the [Spurwerk Dimmed panel](https://github.com/Spurwerk-HQ/Spurwerk/blob/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/theme/themes/dimmed/colours.toml)
  (`#121314`), [opaque contrast](../../crates/flieder-design/src/rgb.rs)
  is 3.65∶1 for the edge (`#7E58C8`) and 9.77∶1 for the link (`#B9BCC1`),
  rounded for display. The edge meets the 3∶1 boundary minimum. Using it
  for link text fails the 4.5∶1 minimum. The [common palette](../../crates/flieder-design/src/palette.rs)
  shares one role between links, focus and primary outlines.

## Implementation order

Start each step with a failing public API test in Flieder. Keep the
existing entry points and the egui pin. Test the host mapping before adoption.

1. **Apply a complete palette.** Share the complete style implementation
   between the brand helper and an entry point taking a resolved palette,
   effective density and motion. Preserve the lower-level calls for hosts
   that own geometry. Switch default → pack A → pack B → default in each
   mode on the same style. Check tables, grids, code, IME, disabled labels,
   focus, selection, primary actions, notices and motion against a fresh
   style. Preserve fonts, cursor preferences and input in progress.
2. **Support distinct roles and views.** Add typed inputs for link ink,
   control edge, inner and outer focus rings, and selection fill, ink and
   indicator where a pack distinguishes them. Keep existing palette
   defaults. Check each pair on its actual surface without weakening
   [palette validation](../../crates/flieder-design/src/contrast.rs).
   Show two differently themed views side by side, including their pop-ups.
   Changing one must leave the other and the surrounding context intact.
3. **Choose and preview user themes.** Extend the [shared picker](../../crates/flieder-egui/src/theme_picker.rs)
   for host-supplied IDs and localised names. Test two packs with the same
   seed, reordered choices, a missing pack and a language switch. Provide
   labelled colour entry and a reversible preview for authoring. **Apply**
   saves the choice, **Cancel** restores the previous theme and **Reset**
   selects the brand default without deleting packs. Keep file operations
   in the host.
   Test keyboard, pointer, disabled states, AccessKit selection, focus,
   long copy and 150% and 200% scaling.
4. **Exercise live changes.** In [Studio](../../crates/flieder-egui-integrations/examples/studio/studio.rs)
   invalidate styles on changes to resolved colours, density or motion,
   including a reload under the same ID and mode. Pass the same roles to
   controls and custom painting. Verify additional windows and previews.
   The [WebView bridge](../../crates/flieder-egui-integrations/src/webview.rs)
   sends only the mode. Verify embedded colours separately before claiming
   support there.

## Spurwerk acceptance

Use the [pack contract](https://github.com/Spurwerk-HQ/Spurwerk/blob/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/docs/adr/0010-themes-as-token-based-theme-packs.md)
and repeat the [consumer comparison](verification.md#existing-consumers)
with the actual catalogue and complete packs. The earlier three-role
comparison cannot establish end-to-end support.

- Round-trip the [settings](https://github.com/Spurwerk-HQ/Spurwerk/blob/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/store-settings/src/settings.rs)
  `theme`, `light-theme`, `dark-theme` and `follows-system`. Keep Dimmed's
  identity when mapped to Dark. Switch between the chosen light and dark
  packs, both contrast modes and [temporary system colours](https://github.com/Spurwerk-HQ/Spurwerk/blob/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/ui/src/look.rs),
  then restore the selected pack. Preserve scale and reduced motion.
- Install a [one-colour override](https://github.com/Spurwerk-HQ/Spurwerk/blob/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/docs/user/src/themes.md),
  reload it, preview a second pack, cancel and restart. A failed reload
  must retain the working theme and explain the error. Verify independent
  workbench, plan canvas and control panel selections as each is adopted.
- Spurwerk owns TOML inheritance, aliases, warnings for ordinary low
  contrast and fallback to the first passing ancestor for safety tokens.
  Check the reserved stop and power symbols, signal meanings, labels,
  patterns and input paths with inert controls. Keep the print style and
  project colours independent.

Record the exact revisions, package versions, renderer and results of the
[host checks](verification.md) before switching. Until a compatible release
passes, retain the affected host components and report the gap in Flieder.
