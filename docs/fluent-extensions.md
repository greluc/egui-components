# Extending Fluent catalogues

A product and its plug-ins can all define `title`. Keep the main
[`Catalogue`](../crates/flieder-i18n/README.md) for application copy and
shared controls. Give each independent set of messages an `ExtensionId`
and look it up explicitly. Use `flieder-i18n` directly or enable `fluent`
on `flieder-egui` and import the same types from `flieder_egui::i18n`.
Existing catalogues and FTL files need no migration.

## Load an extension

For example, a preview plug-in supplies `de.ftl` and `en.ftl`. A user
corrects the German title in `local.ftl`. The English hint is still available.

```rust
use flieder_i18n::{Builtins, CatalogueExtension, CatalogueExtensions, ExtensionId, Language};

let id = ExtensionId::parse("org.example.preview")?;
let de = Language::try_new("de")?
    .source("de.ftl", "title = Entwurf")?
    .correction("local.ftl", "title = Vorschau")?;
let en = Language::try_new("en")?.source("en.ftl", "title = Draft\n    .hint = Read")?;
let mut extensions = CatalogueExtensions::default();
extensions.insert(id.clone(), CatalogueExtension::try_new(1, [de, en])?)?;
let preview = extensions.activate(&id, 1, Builtins::None)?;
assert_eq!(preview.format("title", None)?, "Vorschau");
assert_eq!(preview.attribute("title", "hint", None)?, "Read");
```

An ID has at least two dot-separated parts, at most 128 ASCII bytes
in total. Each part uses lowercase letters, digits and internal hyphens.
One ID occurs once per set. A positive `u32` identifies the extension's
schema independently of the product release. Supply the supported
version from application code. Taking it from the input would accept
an unchecked contract.

1. Build `Language` values in priority order, starting with the preferred
   language. Supply one or more named byte strings per language in load
   order. Each name is a diagnostic label. The loader never opens it.
2. Insert every extension. This checks the envelope and limits and keeps
   each source intact. Activate only recognised ID and version pairs.
   Activation validates UTF-8 and parses native Fluent. The host checks
   required messages, arguments and protected wording on the candidate
   before exposing it to a view. Keep the previous set on failure.
3. Use `extensions.get(&id)` during rendering. Missing or inactive IDs
   return `None`. Absent values and attributes consult only the extension's
   fallback languages. A present pattern that fails to format reports
   the error. References resolve in the language that owns that pattern.

Each chain uses directional isolation and `SharedLabels::Separate`.
Even a local `egui-apply` definition cannot change a typed control label.
`Builtins::None` disables the automatic number function in every language.
`Builtins::Standard` enables Fluent's `NUMBER` in every language. Neither
policy imports application functions, formatters or other namespaces.
Keep an existing custom formatter or host function on the main loader.

## Edit and save

A correction can add a term or message, or replace a complete definition
of the same kind, including its attributes. It applies only to its own
language in its own extension. For the main catalogue, use
`Loader::correction_source(name, text)` or the explicit
[correction file API](files.md#languages-and-corrections).

Build a complete replacement for one active ID and pass a host check.
Flieder keeps the active function policy and requires the same version.
If the load or host check fails, both the original sources and the active
catalogue remain available.

```rust
let edited = Language::try_new("de")?
    .source("de.ftl", "title = Entwurf")?
    .correction("local.ftl", "title = Übersicht")?;
let en = Language::try_new("en")?.source("en.ftl", "title = Draft\n    .hint = Read")?;
let candidate = CatalogueExtension::try_new(1, [edited, en])?;
let preview = extensions.replace(&id, candidate, |catalogue| {
    catalogue.format("title", None).map(drop)
})?;
assert_eq!(preview.format("title", None)?, "Übersicht");
```

For a round trip, iterate `extensions.sources()` in ID order. Save every
ID and `version()`, then each entry in `languages()` with its exact `tag()`.
Keep `resources()` in order with each `kind()`, `name()` and `bytes()`.
This preserves comments, line endings, byte order marks and even opaque
bytes in inactive sources. On reopening, restore the set and explicitly
activate supported versions again.

Flieder has no separate on-disk container for translations. The host
owns the envelope, file permissions, persistence and version migrations.
If a host cannot preserve an unknown field, source kind or unsupported
envelope, keep the original read-only. Never save a partial import.
Migrate a known version into a separate candidate and check the new
contract before switching. Reloading alone never upgrades a version.

## Limits and checks

The [source limits](../crates/flieder-i18n/src/sources/limits.rs) apply to
activation and checked edits, including 20,000 entries per language,
8 KiB per entry, 16 levels of nesting, 16 KiB per expanded pattern and
64 KiB per formatted value. Each language is checked independently after
applying all corrections. The [pattern rules](../crates/flieder-i18n/README.md#files-and-corrections)
apply to every value and attribute, including terms. A cycle or excessive
expansion leaves the active catalogue and its sources intact.

Retention also checks the following bounds before any FTL is interpreted.

| Scope | Limit |
| --- | --- |
| Complete set, including inactive sources | 128 IDs and 16 MiB of FTL bytes |
| One extension | Primary language and up to eight distinct fallbacks |
| One language | 64 sources including corrections, up to 512 KiB each |
| Tag or diagnostic name | 256 UTF-8 bytes. Names must be unique within the language, non-blank and free of control characters. |

`Error::ExtensionLanguage` identifies the ID, language and underlying
diagnostic. Named resource errors include the file label and one-based
line. Inspect the nested `Error::Source` cause for `Error::ExpansionLimit`
or `Error::ReferenceCycle`. For runtime diagnostics use `location` and
`attribute_location` on the active catalogue.

Run the [round-trip tests](../crates/flieder-i18n/tests/extensions.rs),
[limit tests](../crates/flieder-i18n/tests/extension_limits.rs)
and example with `cargo test --locked -p flieder-i18n`. The tests cover
shared IDs, independent corrections, source positions, byte preservation,
malformed input, exact versions and rejected edits.
