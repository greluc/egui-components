# Portable theme format

Flieder UI 0.11.1 reads schemas 1 and 2 and writes schema 2. Readers using
the 0.3.0 packages accept schema 1. See the
[compatibility decision](adr/0008-portable-extensions.md) and
[consumer checks](design/portable-acceptance.md). The design core needs
the `theme-file` feature. The same feature on `flieder-egui` exposes the
types through `flieder_egui::design`. The built-in palettes and control
roles remain available without a parser.

For a renderer-independent editor, use this pin. For an egui application use the
[`flieder-egui` feature](../README.md#flieder-ui) instead.

```toml
[dependencies]
flieder-design = { version = "=0.11.1", features = ["theme-file"] }
```

## Common profile

A file contains one UTF-8 TOML document. Begin with the
[minimal profile](../crates/flieder-design/examples/minimal.theme.toml)
or the [two-application example](../crates/flieder-design/examples/extended.theme.toml).

```toml
schema = 2
id = "coast"
name = "Coast"
accent = "#008478"

[dark]
canvas = "#121314"

[extensions."org.example.reader"]
version = 1
required = false

[extensions."org.example.reader".data]
columns = 2
captions = { de = "Lesen", en = "Read" }
```

| Key | Contract |
| --- | --- |
| `schema` | Required integer. Readers accept 1 and 2. The document writer emits 2. |
| `id` | Required stable key. Use ASCII letters, digits, dot, underscore or hyphen. Empty, `.` and `..` are invalid. A translated label or a changed accent never changes this ID. |
| `name` | Required non-blank display text without control characters. Localised names can live in an extension. |
| `accent` | Required opaque `#RRGGBB` seed. A mode may override any one of its derived roles. |
| `dark`, `light`, `dark-contrast`, `light-contrast` | Optional tables of [common colour keys](files.md#one-theme-per-file). Each mode inherits missing roles independently. All four must pass contrast checks before activation. |
| `extensions` | Optional table keyed by qualified application names. Present only in schema 2. |

Unknown common keys, duplicate TOML keys, incorrect types and unsupported
schemas fail the whole load. A nested `data.dark.canvas` cannot change
`dark.canvas`. Keep the selection of a profile and mode per view in the host.

## Extension envelopes

Quote the entire namespace as a single TOML key. `org.example.reader`
has at least two dot-separated labels. A label contains lowercase ASCII
letters, digits and internal hyphens. The complete name fits in 128 bytes.
`ExtensionId::parse` uses the same rules for [Fluent](fluent-extensions.md).

An envelope contains only a positive `version` in the range of a Rust
`u32`, an optional boolean `required` defaulting to false, and a mandatory
`data` table. Product release metadata such as `"1.4.0"` belongs under
`data`. The host reserves its namespace and validates its own fields.
Version numbers have no implied compatibility.

| Encountered data | Read and edit policy |
| --- | --- |
| Registered name and exact version | Run the registered validator on the complete resolved theme and the payload. Any rejection cancels the entire operation. |
| Registered name, different version | Refuse the document. Preserve the source and use a separate host-owned migration. |
| Unknown optional extension | Keep the full payload, version and required flag. Other namespaces and common colours remain editable. |
| Unknown required extension or envelope field | Refuse the document, including display-only loading without the necessary validator. |
| Future root schema | Refuse the document. Do not retry by dropping fields or changing the number. |

## Application API

`ThemeFile::load` and `ThemeFile::parse` produce a display snapshot.
For editing, start from the original bytes with `ThemeDocument::parse`
or `ThemeRegistry::parse`. Never reconstruct a document from a display
snapshot. The [runnable API test](../crates/flieder-design/tests/theme_document.rs)
shows two applications taking turns with the same file.

1. Implement `ThemeExtension` for the typed product state. Give it a
   namespace and version. Validate the entire payload, including any
   application-specific mandatory fields. Reject unknown semantics the
   application cannot safely interpret. Register each type once with
   `ThemeRegistry::register`. A document retains its validators.
2. Read `theme()`, `extension::<T>()`, `data(namespace)` or
   `version(namespace)`. An unknown namespace has no typed projection.
   Its complete TOML data remains available for inspection.
3. Use `set_name`, `set_accent` or `set_colour` on a candidate.
   Passing `None` to `set_colour` restores inheritance for that mode.
   To edit your own extension, copy its complete table, change the owned
   keys and use `set_extension::<T>`. This replaces the whole owned
   payload. Existing required flags survive. New entries are optional.
4. Every edit revalidates the candidate and checks that it can be
   serialised and parsed back without changing its TOML values. An error
   retains the last valid document and its typed projections. Use
   `ThemeDocumentError::location` and the error source to report the
   failing key, document root or zero-based byte position.
5. Call `to_toml` outside the paint loop. The host checks warnings, handles
   concurrent file changes and commits its own storage transaction. Only
   after success should it replace the displayed snapshot and notify
   affected views. See the [editor example](../crates/flieder-egui/README.md#portable-theme-documents).

The writer preserves TOML values, types, arrays and table membership.
Formatting, comments and ordering of table keys are outside the contract.
Retain opaque original bytes if an application needs exact source fidelity.
No function in the document API discovers files, opens a path, follows a
reference, starts a network request or invokes a device.

## Budgets

| Limit | Inclusive value |
| --- | ---: |
| Input bytes for schema 1 | 65,536 |
| Input and output bytes for schema 2 | 524,288 |
| Extension namespaces | 32 |
| Depth including root and leaf | 16 |
| Values including tables, arrays and the root | 16,384 |
| UTF-8 bytes per non-empty key | 128 |

Use signed 64-bit integers, finite 64-bit floating-point numbers, booleans,
strings, arrays and tables. Quote dates and times as strings. Native TOML
dates and times can lose precision and share a parser representation with
a table starting with `$__toml_private_datetime`. Avoid that reserved key.
Flieder rejects such conversions before offering an editable document.

A compact input can grow when normalised.
The reader may accept such a file while the editor and writer reject its
expanded form. Keep the original file and report the error.

## Migration and rollback

For an application starting with schema 2, create one document per
profile ID directly. [Spurwerk](design/profile-roundtrip.md) uses
`profile.theme.toml` and the optional `org.spurwerk.spurwerk` extension.
The host chooses the variant independently of the profile default.
Folders and ZIP archives carry the document and its accompanying files.

The following steps apply to hosts with existing files to migrate.

1. Preserve the original schema 1 bytes. Parse with the document API.
   Validation keeps the original ID, seed and explicit role overrides.
   Conversion to schema 2 takes place in memory. Loading alone never saves.
2. For a product-specific package, let that product resolve inheritance
   and aliases and validate reserved keys, protected symbols and warnings.
   Preserve the original relationships, metadata and view assignments in
   its namespace. Supply four common palettes that other hosts can render.
3. Export to a separate destination. Reopen with each intended reader,
   compare all four modes and the product's typed state, then let the host
   commit its copy and preserve the selected ID and mode. A repeat migration
   keeps the same schema and values. The [migration experiment](design/portable-acceptance.md#first-launch)
   covers an interrupted save in an isolated test host.
4. Keep schema 1 or the original product pack for readers pinned to 0.3.0.
   On failure or rollback, restore the previous selection and source.
   Never strip an extension to make a file readable by an older application.
