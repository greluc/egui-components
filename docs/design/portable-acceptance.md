# Portable theme and Fluent consumer checks

These checks cover the source after [Flieder 0.3.0](https://github.com/greluc/flieder/tree/v0.3.0)
and [the tiles adapter](https://github.com/greluc/flieder/pull/5).
The tested Flieder revisions are `1992016231b148d4b3fb5c056e24df7719bd089d0a44c2459ec005bd4181e88d`
for documents, `75b1629eeac888818a9c07ae28e28afd25dfc0b963abe39394b3086c84f14ebe`
for Fluent and `4cfc7bb64dca9f060af205745a4692fe069a66af547d0ed7ade5df4acce83d5a`
for editor integration. Flieder 0.3.0 cannot read schema 2.
The [registry comparison](profile-roundtrip.md) distinguishes new
schema 2 documents from the earlier migration experiments below.
Spurwerk starts with one `profile.theme.toml` per profile ID.
It has no released personal themes to convert or copy on first launch.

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

## A full library of user packages

Four further Windows tests passed against Flieder
`65a766ad8be4aef809df17768416e43608be58ca821a99fc450f087a79fcdda3`.
Build each export separately with its own theme resolver, `NativeFileService`
and folder reader. Use `user-packs` for #396 and `data-root` for #397.
The isolated host ran a migration and a directory limit test for each revision.

1. Start with **256 user package folders**, `pack-000` through `pack-255`,
   each with a manifest and a colour file. Bundled themes are additional.
   The test wrote 256 separate schema 2 documents alongside the folders.
   Each held its original texts in one optional extension. The registered
   validator parsed the pack and checked the manifest ID against the shared ID.
2. Read both representations, compare the sources and group each verified
   pair by ID before installation. Both resolvers accepted all 256 user
   packages. All IDs, German names and previous modes matched. On restart
   the host wrote zero copies and the installed themes matched exactly.
3. As a counterexample, add one visible folder named `a-duplicate` with
   the contents of `pack-000`. Both readers counted directories in name
   order before checking identity. Both returned `TooManyPacks` for
   `pack-255`, the selected profile. Deduplicating after this scan cannot
   recover the displaced package. A migration must keep generated copies
   out of the legacy folder count or pair them before applying that limit.

| Consumer | Selection and import checks |
| --- | --- |
| #396 | The extracted `look.rs` selector retained `pack-254` for light, `pack-253` based on Dimmed for dark and `pack-255` for no preference. Both high-contrast signals chose the matching bundled theme. With system following off, all five signals retained `pack-255`. The real ZIP reader accepted the same pack at the archive root and inside one folder. Installing the latter and importing it again at capacity preserved all 256 identities and required zero further copies. |
| #397 | The extracted `workbench.rs` lookup selected the fixed `pack-255` by ID and returned no theme for an absent choice. This case used folders only. |

These are test fixtures for the existing import paths. The owner still
decides how Spurwerk distributes, stores and replaces portable packages.

## Concurrent safety and contrast findings

One user package based on Dark set `safety.stop-fill` to `#FFFFFF00`,
`text.secondary` to `#404040` and `text.link` to `#6B88A9`. Both revisions
returned one replacement from `InstalledTheme::replaced()` **and 18**
entries from `contrast_problems()`. The effective Stop colour came from
the base. After an unregistered reader changed the common accent and saved,
the original token text survived. Reinstalling recovered all findings with
bit-identical ratios. All four shared palettes remained valid. In #396
`check` also supplied the Stop location and eight direct contrast locations.
Ten derived pairs had no location.

The host needs both collections. In the tested versions `theme_warning`
in #396's `look_fields.rs` and #397's `settings_dialog.rs` returns immediately
after a replacement. The isolated host instead formatted both existing
German catalogue messages. It compared each raw `ratio` with `minimum`
before formatting. The link on panel `#1D1F22` measured 4.49900026652150853
against 4.5. The existing two-decimal display gives 4.50. For this value
and a separate exact 4.499 input, an additional host-side Fluent message
produced “knapp unter 4,50 zu 1”. This wording was exercised in the test
host only. Flieder retains the personal data while the application resolves
protected colours, computes findings and presents the warnings.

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
