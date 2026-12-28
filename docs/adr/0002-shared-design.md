# 0002 — Share visual roles, language keys and accessible controls

On 28 December 2026 the owner approved the four-mode target, a common library
and preservation of product profiles. This extends [0001](0001-library.md).
The owner also requested one existing typeface as a library option.

## Decision

Use `flieder-design` without dependencies for logical roles, preferences, contrast,
profiles and text keys. Consumers with a different egui version or a headless
tool can use these contracts directly. Keep the 0.38.1 adapter, accessible
controls and optional Noto Sans in `flieder-egui`. The adapter re-exports
the core as `design`. Host defaults remain overridable.

Noto Sans is the recommended common face. The Regular files evaluated from
the product trees exposed 2,965 mapped code points for Noto Sans, 951 for IBM
Plex Sans and 263 for the bundled Lato subset through the Windows glyph map.
These counts apply to those files only. The first two measured within two
logical points on a short German sample at size 14. The Noto pair adds
1,246,624 bytes of uncompressed font data when embedded. Hosts with their
own faces avoid this cost by leaving the feature off.

## Consequences

Duplicated implementations leave fixes for keyboard and contrast behaviour
out of sync. Sharing a complete shell would couple railway control, game
adapters and data review to unrelated release schedules. The [design contract](../design/README.md)
therefore specifies common semantics and host responsibilities.

Keep both packages unpublished until reviewed separately. Use the existing
signed revision workflow for the desktop comparison. Registry-only hosts
wait for reviewed releases. Roll back each consumer independently by restoring
its previous pin, settings interpretation and local adapter.
