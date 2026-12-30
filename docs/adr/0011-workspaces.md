# 0011 — Shared application workspaces

Accepted by the owner for all Flieder applications. Design F replaces the
product default in [0006](0006-personal-themes.md) and the application
palette, primary action and accent saturation rules in [0009](0009-lime.md). The [identity decision](0010-identities.md) stands.

## Decision

Use the same [workspace hierarchy](../design/workspaces.md) for existing and
new applications. The ordinary brand call resolves this design. A host
retains its own product names, data, commands and protected signals. Keep
the study's comparison controls and alternative designs out of the product.

Highlight at most one action per task. Pair deep violet with the standard
light ink in both ordinary modes and pure white in both contrast modes.
Reserve lime for identity artwork and short highlights on the violet brand
field. Separate selection from keyboard focus and the default dialog role.
Use the full hit area and a visible focus outline outside the action edge.

Separate the frame, divider and grid from the stronger boundaries needed to
identify an input or interpret data. The pale violet active edge deliberately
follows the reference. Assess accent, focus, marker and link by rendered
contrast and a second cue. Retain the 45% minimum HSV saturation for the
three default status inks. Dark error ink needs additional lightness over
selection. Keep warning, success, error, protected signals and chart series
independent from primary actions. Use system colours in forced colour mode.

## Compatibility and adoption

The existing palette fields and theme file keys remain valid. Derive the
extra layers and action states with `Palette::workspace`. Keep the identity
of saved presets, raw personal seeds, explicit surfaces, control overrides,
dimming and language extensions. Update product-supplied defaults as a set.
A previously shipped value alone does not establish a personal choice.
Never infer a safety signal from a theme or silently recolour one.

This changes screenshots, tab geometry, overflow behaviour and primary
contrast. Run the [migration checks](../design/verification.md#shared-workspaces)
on the release candidate with each host's actual fonts, catalogues and
protected surfaces. Publish matching libraries and portable exports together
after release approval. A local checkout with the preceding manifest version
does not represent that registry release.

## Rollback

Restore the preceding dependencies, lockfile, generated exports, bundled
palettes, layout adapters and reference images together. Revert calls to
new APIs before rebuilding. Retain stored preferences, documents, artwork
and application data. Recheck focus, popup bounds and protected commands.
