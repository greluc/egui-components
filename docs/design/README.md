# Shared desktop design

This is the common contract for interaction, type, colour and language.
Use the [component API](../components.md) and [repository checklist](../development.md)
alongside each host's product rules.

## Choose a profile, then a mode

`Profile::resolve` takes the personal choice, team default and product default
in that order. A profile holds only a seed and density. Names, storage and
distribution belong to the host. A team never overrides personal contrast,
motion, language or application permissions.

`Preference::Fixed` preserves the chosen mode. `Preference::System` takes a
resolved platform mode and falls back to the product choice when unavailable.
React to desktop changes only while following the system. Keep platform-native
colour overrides, such as a custom contrast palette, in the host adapter.

| Mode | Canvas | Panel | Primary text | Minimum text | Boundary and focus |
| --- | --- | --- | --- | --- | --- |
| Dark | `#14121B` | `#1F1C29` | `#F8F6FF` | 4.5∶1 | 3∶1 |
| Light | `#F6F5FA` | `#FFFFFF` | `#1E192A` | 4.5∶1 | 3∶1 |
| Dark contrast | `#000000` | `#000000` | `#FFFFFF` | 7∶1 | 3∶1 |
| Light contrast | `#FFFFFF` | `#FFFFFF` | `#000000` | 7∶1 | 3∶1 |

Deep violet `#58279C` is the library seed. Sky `#7CC3EF`, orange `#E77E23`,
teal `#008478` and arbitrary opaque sRGB seeds use the same algorithm.
Preserve the original seed. Recompute the rendered palette on a change.

- `accent_fill` and `on_accent` are a pair. Choose the better of white and
  black text and adjust the fill towards the opposite endpoint only as far
  as needed to pass the text target.
- `accent` is link ink, button outline and focus. Test against canvas, panel,
  control and selection. Lighten or darken towards the passing endpoint in
  eighths, rounding each channel step upwards. This keeps the violet button
  deep while its focus indicator stays light against dark panels.
- Secondary text and success, warning and error ink meet the text target on
  all four surfaces. Status words, shapes and accessible roles carry meaning
  independently of hue. A theme cannot reassign domain or safety meanings.

Use [WCAG relative luminance](https://www.w3.org/TR/WCAG22/#dfn-relative-luminance)
for opaque colours. Compare raw ratios, then round for display. Recheck
composited pixels and host overrides. These product targets do not certify
a complete application.

## Geometry and type

Use logical points. Start with a four-point grid, six-point control corners
and twelve-point notice padding. Compact, comfortable and touch controls use
minimum heights of 28, 36 and 44 with gaps of 6, 8 and 12. Increase these
for longer content, platform requirements or small zoom factors. Maintain
24 × 24 effective targets and allow text to wrap before clipping. At 80%
scale, start at 30 logical points for a 24-point target. Preserve stricter
safety sizes and a distinct press policy in the product.

Use [Noto Sans](../../crates/flieder-egui/assets/noto-sans/README.md) Regular for supporting
text at 12 and controls and body at 14. Use SemiBold at 20 for headings.
Use the same UI family for every profile, including existing installations.
Hosts retain fixed-width fonts, script fallbacks and brand artwork. Keep a minimum of three clear points for the 1 + 2 focus outline.
Underline selection independently. Reduced motion sets transition and scroll
duration to zero. Use static progress in hosts that disallow continuous animation.

## Languages and accessibility

`Message::ALL` provides 26 stable keys. Pass a resolved host translation to
`Message::resolve`. Missing or blank copy falls back to German for a German
primary language subtag and British English otherwise. `Message::fluent_resource`
exports the same keys with translator context. Host language packs, typed
parameters, plural rules and complete sentences stay intact. Never infer
command identity from translated copy. Test live changes for preserved selection,
drafts, caret, focus, reading order, glyphs and bidirectional shaping.

All four applications target [shared themes and the shared Fluent runtime](../hosting.md).
The product keeps its resources, approval rules and translation boundaries.
`Theme::BUILT_INS` contains Violet, Sky, Teal and Orange. Store a custom colour
with its type. Keep a team's stable identity separate from the translated name.

## Adoption

| Host | Preserve | First shared checks |
| --- | --- | --- |
| P4KX | Orange, Noto Sans, 36-point rows, 44-point controls, logo, native frame | Offline profile fixture with Fluent and AccessKit. Convert direct colour references and native frame together. |
| Spurwerk | Deep violet `#3C1F66`, Noto, Dimmed, system contrast, TOML packs, safety controls | Validate actual pack roles against the core. Keep viewport and canvas alternatives. |
| Tallyline | Sky, slate, Noto Sans, JetBrains Mono NL, signed deltas and explicit test status | Four Sky palettes and both previews. Preserve the saved dark contrast key and add light contrast through a reviewed schema change. |
| AnotherCrewLink | Existing 37 languages, typed intents, overlay, audio and Slint delivery | Compare all modes in the egui adapter. Verify shaping, native windows and installed workflows before cutover. |

Each host admits its own dependency and keeps its legal and release checks.
The [decision](../adr/0002-shared-design.md) explains why the core and adapter
have distinct compatibility boundaries.
