# 0006 — Personal themes in egui applications

Accepted. The owner requires Flieder UI to support applications
across brands and let people personalise them with their own themes.
Spurwerk needs to preserve installable user packs during adoption.

> [0009](0009-lime.md) updates the greluc default and distinguishes the
> named preset from a personal choice of the same violet seed.

## Decision

An application supplies its brand default. People can choose a preset,
their own accent or a complete theme pack and return to the default.
The host decides which choices to offer. Preserve existing choices during
adoption. A change of theme leaves the mode preference, language, text
scale, density and reduced motion intact. Forced system colours take
precedence without overwriting the saved theme.

This supersedes the ban on colour choosers and the restriction of profiles
to migration and external hosts in [0005](0005-flieder.md) for egui.
Keep violet as the greluc default. A personal choice changes the working
interface. It leaves supplied marks, official brand tokens, publications,
project data and the meaning of domain signals intact.

Keep the [shared theme contract](0003-themes-and-fluent.md). Flieder owns
semantic roles, contrast calculations, reusable controls and egui styling.
Hosts own the pack format, identity, loading, inheritance, storage, product
rules and user-facing diagnostics. A theme cannot change commands, remove
non-colour cues or replace reserved safety symbols.

## What 0.2.0 supports

The [release decision](https://github.com/greluc/flieder/blob/v0.2.0/docs/adr/0005-flieder.md)
restricted how applications could use the library. The
[theme model](../../crates/flieder-design/src/theme.rs),
[profiles and surfaces](../../crates/flieder-design/src/profile.rs) and
[accent picker](../../crates/flieder-egui/src/theme_picker.rs) remain public.
The picker accepts one custom colour. A pack can define many roles.

The complete [0.2.0 egui style](https://github.com/greluc/flieder/blob/v0.2.0/crates/flieder-egui/src/appearance.rs)
constructs the violet palette internally. The lower-level calls preserve
host settings. In particular, applying another palette over the complete
brand style can leave colours from both themes on screen.

## Adoption and rollback

Use the [host guide](../hosting.md#personal-themes) and the
[tested role mapping](../design/personal-themes.md). The shared API adds
no dependency and changes no stored format. Publication and application
cutover require separate decisions. Keep existing controls where the
released API cannot yet express the host's roles.

On failed adoption restore the last tested adapter, pin and lockfile
together. Retain the person's packs and preferences. Restoring the brand
default is a reversible choice in the application.
