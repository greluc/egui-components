# Loading external themes and translations

Files are explicit local inputs. An application chooses paths, permissions,
pack discovery and persistence. Construct a candidate outside the paint loop,
validate product keys and reserved roles, then replace the live snapshot in
one step. Keep the previous snapshot and report the path and diagnostic
if any step fails. A reload can change values without changing the ID.

## One theme per file

Enable `theme-file` in `flieder-design` or `flieder-egui`. A UTF-8 TOML
file can be as short as the following example.

```toml
schema = 1
id = "coast"
name = "Coast"
accent = "#008478"

[dark]
canvas = "#121314"
link = "#B9BCC1"
```

The stable ID uses ASCII letters, digits, dots, underscores or hyphens.
Keep IDs unique within the offered set. Treat a display name as plain text.
All colours use opaque `#RRGGBB`. Schema 1 accepts at most 64 KiB.
The [portable format](portable-themes.md) adds versioned extensions in
schema 2 with a 512 KiB budget for the complete file.
It resolves the original accent against the chosen backgrounds, applies
the explicit roles and checks the unrounded contrast of every mode.

Each optional table `[dark]`, `[light]`, `[dark-contrast]` or
`[light-contrast]` can override the following keys.

| Area | Keys |
| --- | --- |
| Surfaces | `canvas`, `panel`, `control`, `selection` |
| Text, marked ranges and commands | `text`, `secondary`, `border`, `accent`, `accent-fill`, `on-accent` |
| Status | `warning`, `error`, `success` |
| Interaction | `link`, `edge`, `focus-ring`, `focus-inner`, `item-fill`, `item-ink`, `indicator`, `raised`, `hovered`, `pressed` |

See the [complete file](../crates/flieder-design/examples/harbour.theme.toml)
and [selection contract](design/personal-themes.md#selection-and-focus).
Unknown common fields and duplicate keys fail the load. A contrast error
identifies the mode and pair. Use `ThemeFile::parse` for display.
When editing, retain the whole `ThemeDocument`. Use `ThemeRegistry` when
an application needs to validate its own extensions.
Keep the existing host resolver for a different file format or for inherited
packs and product-specific safety rules.

## Languages and corrections

Use [Fluent extensions](fluent-extensions.md) for independent catalogues
with their own messages, corrections and fallback languages.

Enable `fluent` in `flieder-egui` or use `flieder-i18n` alone. Supply the
language tag separately from the file name. For example, a French pack in
`fr.ftl` can contain the following definitions.

```ftl
heading = Titre
    .hint = Afficher
header = { heading }
egui-apply = Appliquer
```

A correction in `fix.ftl` can replace `heading` and its attributes.
A reference from `header` resolves the corrected value in the same bundle.

```ftl
heading = Titre corrigé
    .hint = Lire
```

```rust
use flieder_egui::design::{Mode, ThemeFile};
use flieder_egui::i18n::{Catalogue, Options};
use flieder_egui::{Density, Motion, ViewTheme};

let pack = ThemeFile::load("coast.theme.toml")?;
let theme = ViewTheme::from_file(&pack, Mode::Dark, Density::Compact, Motion::Reduced);
let french = Catalogue::loader("fr", Options::default())?
    .file("fr.ftl")?
    .correction("fix.ftl")?
    .finish()?;
assert_eq!(french.format("header", None)?, "Titre corrigé");
```

For a product namespace with no implicit definitions, select
`builtins(Builtins::None)` and `shared_labels(SharedLabels::Separate)`
on each loader, including every fallback. A fallback that enables a
disabled facility fails at `finish()`. Corrections replace a whole entry
of the same kind. They cannot replace a function or convert a message to
a term. Use `location(id)` for a value and `attribute_location(id, name)`
for the source of a specific attribute in the fallback chain.

At `finish()`, Flieder checks each message, term and attribute against a
16 KiB expanded source limit. Each reference counts again, including
references in arguments, selectors and all variants. A correction can
increase the size of another file's pattern. The diagnostic points to
the pattern that exceeds the limit. Cycles fail during this check.
For in-memory imports, use `source` and `correction_source` on the same
loader. Reserve the anonymous `try_new` constructors for trusted resources
reviewed with the application.

The host can register a specific function and set its
number formatter and isolation independently. A missing reference fails
formatting, even when a shared control label exists. Keep an approved
fallback for protected text in the application. See [limits and
diagnostics](../crates/flieder-i18n/README.md#files-and-corrections).
