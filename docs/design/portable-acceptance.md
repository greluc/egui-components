# Portable theme and Fluent consumer checks

These checks cover the source after [Flieder 0.3.0](https://github.com/greluc/flieder/tree/v0.3.0)
and [the tiles adapter](https://github.com/greluc/flieder/pull/5).
The tested Flieder revisions are `1992016231b148d4b3fb5c056e24df7719bd089d0a44c2459ec005bd4181e88d`
for documents, `75b1629eeac888818a9c07ae28e28afd25dfc0b963abe39394b3086c84f14ebe`
for Fluent and `4cfc7bb64dca9f060af205745a4692fe069a66af547d0ed7ade5df4acce83d5a`
for editor integration. Product adoption needs a separately tested stable
release on crates.io. The existing stable release cannot read schema 2.

## Public tests

Run the following from the Flieder workspace with the locked toolchain.

```powershell
cargo test --locked -p flieder-design --features theme-file --test theme_document --test theme_limits --test theme_file
cargo test --locked -p flieder-i18n
cargo test --locked -p flieder-egui --no-default-features --features theme-file,fluent,tiles,icons --test theme_editor --test theme_file --test view_theme --test tiles --test icons
```

| Application task | Public API and evidence |
| --- | --- |
| Resolve or migrate one document | [ThemeDocument and ThemeRegistry](../../crates/flieder-design/tests/theme_document.rs) preserve the ID, explicit and inherited roles, arrays, nested values, versions and foreign payloads. Two validators edit in turn. |
| Reject an ambiguous or oversized candidate | [Limits](../../crates/flieder-design/tests/theme_limits.rs) exercise exact boundaries, UTF-8, source positions with BOM, duplicate keys, types, non-finite numbers, timestamp conversion and expansion on write. |
| Confirm or cancel an edit | [Draft and theme_editor](../../crates/flieder-egui/tests/theme_editor.rs) check Enter, AccessKit and rollback on a contrast failure in an inactive mode. |
| Update only the chosen view | [ViewTheme](../../crates/flieder-egui/tests/theme_file.rs) keeps the sibling and parent styles independent in every mode. |
| Localise a product or plug-in | [CatalogueExtensions](../../crates/flieder-i18n/tests/extensions.rs) preserves inactive sources and isolates fallbacks and corrections. [Collisions](../../crates/flieder-i18n/tests/collisions.rs) include duplicate attributes and built-in functions. |

The editor uses the complete [document](../portable-themes.md) as its
source. A colour snapshot alone cannot preserve a foreign extension.
Spurwerk keeps its own windows, egui 0.38.1 and egui_tiles 0.19.0 with
`tiles::hosted`. The `icons` feature supports common SVG actions.
Application symbols, sizes, colours and command dispatch stay with the host.

## Isolated product comparison

Use two separate Cargo packages with the original theme crate of
[Spurwerk #396](https://github.com/Spurwerk-HQ/Spurwerk/pull/396)
at `76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa`
and [#397](https://github.com/Spurwerk-HQ/Spurwerk/pull/397)
at `50d6513c76b810be10acc760e3c6177b87bb27101601274e192bceab96ffe056`.
Retain the template, shipped profiles, specification licences and the
colour table in `docs/design/system/03-colour-and-themes.md`. The check
covers the manifest, pack, installed profile, token file, alias and limit
modules together with ADR-0010, ADR-0022 and architecture 04 §7.7.
Use the gallery stylesheet from [Depot #1](https://github.com/Spurwerk-HQ/Spurwerk-Depot/pull/1)
at `289b4633fea0ff600ed42be9d52e413ab1e9e4b90a52fb735f5d032d62b63962`.

On Windows with Rust 1.101.0, TOML 1.2.3 and `flieder-design/theme-file`,
`cargo test --offline --locked --lib --tests` passed 55 and 28 original
tests plus 21 isolated comparisons. The isolated consumers used the
following temporary model. Its field names do not prescribe a product
package format.

1. Resolve four sets of 23 common roles for a single ID. In one optional
   extension store five profile tables keyed by ID and source name, plus
   three view selections. Retain localised names, pack version, author,
   licence, bases, aliases, dimmed settings, accents, colour and line
   roles, font, spacing and motion. Compare the compact and fully resolved
   cases with the host's `Pack::parse`, `install` and `check`.
2. In a second extension model the gallery selection and 101 CSS property
   declarations in standard, dimmed, contrast and forced-colour scopes.
   Depot supplies a real stylesheet and has no native TOML reader.
3. Register only the current application's validator. Change the common
   document and owned settings, save, open in the other application,
   edit and return. Compare nested tables with the original values and
   the shared colours with both readers. Verify that a third, unknown
   namespace remains opaque.
4. Retain checks for a user ID colliding with `light`, missing and cyclic
   bases, invalid references, warnings with locations, and protected
   colour, symbol and command mappings. The shipped alias list is empty.
   The alias case uses a synthetic reference from the host tests.
   Reject attempts to replace Stop and power actions in the consumer.

## First launch

The test host automatically writes a separate copy beside the original.
It reopens and validates the copy before committing the new selection.
A second launch retains even a renamed copy byte for byte. Injecting a
failure after synchronising half the output leaves no published copy.
The source and view selections remain byte-identical. Retrying succeeds.
Only the isolated host performs file operations. Neither a directory
layout nor ZIP handling is part of the portable contract.

The test profile `evening` inherits from `dimmed`. The workbench keeps
`evening` and its previous mode, the canvas keeps `dimmed` and the control
panel keeps high-contrast light. Each common palette remains selectable
under the same ID. A low-contrast personal setting stays unchanged in
the product payload. The host warns about secondary text `#404040` and
resolves the error and transparent Stop roles to protected colours.
It can retain the previous display while asking for a decision.
The four common palettes still meet their contrast requirements.

## Measured limits

Sizes refer to complete serialised schema 2 documents in UTF-8 bytes.
The five shipped packs in #396 contain 13 TOML files totalling 18,774
bytes. The #397 reference contains five files totalling 12,355 bytes.

| Contents | Compact | Fully expanded |
| --- | ---: | ---: |
| Five #396 packs, four palettes and three saved views | 19,430 | 43,914 |
| Same with modelled Depot data | 23,374 | 47,858 |
| Same five packs with the separate #397 reference | 26,897 | 51,381 |
| Synthetic pair of equally large expanded namespaces | — | 85,398 |

Both realistic consumer representations fit the legacy 64 KiB budget.
A synthetic set of five shipped and 251 personal profiles with the gallery
uses 147,079 bytes. A separate limit test combines 16 token files of
262,144 bytes each including comment padding, 4,096 semantic values,
eight base levels and eight reference levels. The portable values occupy
121,803 bytes. The host rejects each source limit plus one independently.

Two valid personal profiles using 65-byte colour keys occupy 346,588
and 346,586 bytes individually with the reference data. This motivates
the **512 KiB** document budget. Together they need 667,282 bytes.
The product resolver accepts this set. Flieder refuses both the oversized
input and a change that would produce it. Preserve the source and current
selection. Never silently omit keys, comments needed by a product, or an
entire namespace to fit. Retain original bytes separately where required.
The [full limits](../portable-themes.md#budgets) also apply to expanded output.

## Fluent comparison

The isolated loader used 20 named FTL files each for `de-DE` and `en-GB`
from #396. All 3,048 formatted messages and their source positions matched
the original loader with synthetic argument values. Checks included
fallback in each direction, a local correction and reopening the preserved
sources. See [Fluent extensions](../fluent-extensions.md) for the API,
bounds and activation rules.

The consumer runs used isolated fixtures and the original resolvers.
The fixtures contain no deployed migration. Product builds, persistent
upgrades in the installed application, native screen readers, physical
input devices and hardware operation remain outside this evidence.
