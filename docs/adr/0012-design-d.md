# 0012 — Design D for all Flieder applications

Accepted by the owner. This decision supersedes the application palette,
action colours, navigation and layout of [0011](0011-workspaces.md).
It keeps the [identities](0010-identities.md), protected commands, focus
rules, control targets and personal theme contract.

## Decision

Use one horizontal workspace bar, a task heading and a primary work area
with adjacent details. The current task has a three-point underline.
A local view has a tinted surface and its own three-point underline.
Pictures, rows and a data sheet share one selection, search and filter.
Show a separate details route with a return action when two panes cannot fit.
An application chooses views that suit its data. It keeps its logo,
vocabulary, artwork, command routing and permissions.

The [colour contract](../design/README.md#resolve-appearance) separates
the navigation marker from local selection. In Dark use lime for the
workspace marker and one principal action. Violet identifies local views,
links and selected objects. Use violet actions in Light. Match local
markers to the default UI accent. Use `#BD75FF` on the dark selection
`#362657` (4.55∶1). In Dark high contrast, use `#C383FF` on `#101418`
(7.05∶1 or better). Both light modes use `#6720B0`. Preserve forced
system pairs. Publication headings and links have separate roles so
a personal accent cannot change the printed document.

The light control border is `#78848F` because
the study's `#85919D` falls below 3∶1 on selected items. Decorative lines
may be quieter. Check text, focus, selection and protected signals against
their actual backgrounds. Retain the 45% minimum HSV saturation for the
three standard status inks and pair status with text and a second cue.

## Compatibility and adoption

The public preset and derived layers change together. Keep the existing
theme schema and the stored origin of each choice. Resolve the new
`nav-marker` from the user's accent or selection indicator in a custom
palette. Keep the original greluc and LucWerk identity fields for print,
presentations and artwork. A product brand stays in its host.

Refresh all application defaults, adapters, portable exports, embedded
sheets and visual references as one release. Run the
[host checks](../design/verification.md#shared-workspaces) against the
candidate first. Do not equate this development tree with a published
package bearing the same manifest version.

## Rollback

Return the dependent crates, lockfile, generated files, layouts and bundled
profiles to the last reviewed set. Remove calls to the new workspace slots
before downgrading. Keep user documents, personal choices, protected
signals, shortcuts and application data intact.
