# 0013 — Desktop size until touch is confirmed

Accepted by the owner for all Flieder applications. This supersedes the
unknown-input fallback and unrestricted Touch choice in
[0007](0007-control-size.md). It retains [Design D](0012-design-d.md)
and the existing logical sizes.

## Decision

Use Comfortable by default. Honour a compact desktop preset or an explicit
desktop choice. Require positive evidence for Touch, even if a preference
or a theme requests it. A current platform report or a direct touch
establishes availability. Window width, scaling, tablet layout, a coarse
pointer alone and an absent report do not.

Use [the size matrix](../design/density.md) for all application windows.
On a confirmed hybrid, Automatic selects Touch and an explicit desktop
choice remains valid. With touch as the only known input, keep 48-point
targets. Preserve saved choices across device changes. Complete the
current gesture against its displayed layout before resizing. Recheck
input availability after device changes and on resuming an application.

## Compatibility and adoption

The public resolver signature and stored keys stay the same. Unknown
devices and desktop-only devices with a saved Touch choice now use the
desktop default. Pass confirmed touch to the binary input helper only
while it is available. Replace host branches that infer touch from the
absence of a mouse. Apply the same effective size in native and embedded
content. Include the input adapter in offline HTML exports or provide a
verified capability report in the host.

Repeat [host checks](../design/verification.md) with no report, keyboard,
mouse, direct touch, combined hardware and removal. Preserve the larger
targets required by the platform and by enlarged text. Record any
product-specific exceptions in the host before adoption.

## Rollback

Restore the previous resolver, host integration and generated assets as
one set. Keep preference keys, palettes and protected commands intact.
