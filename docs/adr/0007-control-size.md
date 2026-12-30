# Control size and system preferences

> [0013](0013-touch.md) supersedes the unknown-device fallback and
> eligibility for an explicit Touch choice.

The owner requested saved control sizes on hybrid machines and independent
system updates. This decision covers local implementation. It narrows the
hybrid rule in [0005](0005-flieder.md) to automatic sizing. The colour
and identity rules in [0006](0006-personal-themes.md) continue to apply.

## Resolution

Keep the saved size distinct from the effective size. Use Touch on unknown
and touch-only systems. Automatic on a hybrid uses Touch. A person with a
precise pointing device can explicitly choose Compact or Comfortable on
that hybrid. On a precise-only desktop the application can default to
Compact in place of Comfortable. Preserve a choice across restart, zoom
and device changes. A pointer event alone never changes capabilities.
[Control size](../design/density.md) defines the visible and interactive
measurements and the migration from two-state input.

A host may offer external themes and language corrections. It chooses
paths, trust, product-specific validation and the fallback. Separate
system reports from the saved colour choice. Continue to apply changes
to text, caret width and motion under a fixed palette. For hosts whose
initial DPI includes text scaling, compensate once using the initial text
factor. Use the actual display scale for artwork. A host may provide two
approved symbol colours and a local backing for symbols that lack contrast.
Leave host commands, reserved colours and all independent input paths in
the application.

## Compatibility and rollback

Keep egui 0.38.1 and the existing minimum compilers. Keep the two-state
input and catalogue constructors available. The visible geometry of
compact actions and the control type scale change. Plan a coordinated
0.3.0 minor release of the three public crates after consumer verification.
Leave the current release manifests and tags alone during development.

For rollback restore the previous tested host, lockfile, CSS and tokens
together. Keep the user's stored preference and files. Earlier versions
can continue using the automatic safe target and the host's catalogue.
A new registry release and migration of any product need their own approval.
