# flieder-i18n

Use the [Flieder UI](https://github.com/greluc/flieder) Fluent runtime without a renderer.
Use `Catalogue::try_new` and `Catalogue::try_new_with_options` for trusted
resources shipped and reviewed with the application. These anonymous inputs
remain outside the file limits, including expansion and cycle checks. Use
`Catalogue::loader` for imported text, including text already in memory.
The [integration guide](https://github.com/greluc/flieder/blob/v0.11.3/docs/hosting.md) describes the language rules.

Version 0.4.0 adds versioned product and plug-in catalogues without
requiring a feature flag. An egui host can enable `fluent` on `flieder-egui` 0.11.3
and import the same API through `flieder_egui::i18n`.

```toml
[dependencies]
flieder-i18n = "=0.11.3"
```

For narrow list and inspector navigation, the source catalogue provides
`Message::ShowDetails` (`egui-show-details`) and `Message::BackToList`
(`egui-back-to-list`). Both accept host translations.

## Files and corrections

Pass the locale and trusted paths explicitly. Each successful load produces a
single concurrently readable bundle per language. Keep the active catalogue
until the replacement passes the application's own checks.

```rust
use flieder_i18n::{Catalogue, Options};

let labels = Catalogue::loader("fr", Options::default())?
    .file("fr.ftl")?
    .correction("local-fixes.ftl")?
    .finish()?;
let original = labels.location("heading");
# Ok::<(), flieder_i18n::Error>(())
```

Named sources reject repeated attribute names within each message or
term, including in corrections. If a function or shared label conflicts
with a named definition, the diagnostic identifies its source and line.
Ordinary files reject duplicate definitions. A correction can add entries
or replace a whole message including its attributes, or a whole term.
Fluent uses one name for `brand` and `-brand`. A correction cannot change
a message into a term, replace a term with a message, or overwrite a host
function. References within the same language see the replacement.
Use `source(name, text)` and `correction_source(name, text)` for in-memory
UTF-8 sources. Prefer `Options::fallback` for another
locale. Only missing values and attributes consult that chain. A formatting
error returns no partial text. Use a reviewed application fallback for
protected terms.

Choose `builtins(Builtins::None)` to omit NUMBER. Register approved
functions with `function`. Independently, `shared_labels(SharedLabels::Separate)`
keeps `label(Message::Apply)` outside the product's message namespace.
Configure each fallback before passing it to the next loader. `finish()`
rejects a fallback that re-enables integrated labels or built-ins disabled
by the caller. A fallback can be more restrictive. The `try_new` and
`try_new_with_options` constructors retain integrated labels and built-ins.

Named resources accept up to 64 files of 512 KiB, 20,000 entries of 8 KiB,
16 nested expressions or calls, 16 KiB per expanded pattern, 64 KiB of
formatted text and eight fallback languages. See `sources` for the public
limits. File errors include the path and one-based line.

`Loader::finish` checks the final definitions after all corrections and
before formatting shared labels. Each message value, term value and
attribute has its own inclusive `sources::EXPANDED_BYTES` limit of 16,384
UTF-8 bytes. Count the source from the start of its header line to the next
entry, attribute, top-level comment or end of file. This includes syntax,
indentation and line endings. A leading byte order mark is removed.

Add the expanded size of each referenced pattern in the same bundle on
every occurrence. This includes nested placeables, positional and named
arguments, selectors and every variant, even when only one will be shown.
References to integrated defaults count their generated Fluent definitions.
Missing references keep their usual formatting diagnostics. Host functions,
arguments supplied at run time and the formatted result are separate from
the source budget. Keep host work bounded and validate dynamic inputs.

Match `Error::Source { path, line, cause }` and inspect `*cause`. An
`Error::ExpansionLimit { id, bytes }` identifies the oversized pattern and
its measured size. Shorten it or reduce its repeated references.
`Error::ReferenceCycle { id }` identifies a pattern in a cycle. Remove the
circular reference. IDs retain the term prefix and attribute suffix, for
example `-unit.case`. The line points to that pattern's own header.

For a formatting error, use `location("heading")` for
the value or `attribute_location("heading", "hint")` for its attribute.
Each returns the entry's starting line in the file supplying that pattern.
A local translation can supply the value while a fallback supplies its hint.

## Product and plug-in extensions

Keep the main `Catalogue` and add a separate `CatalogueExtensions` set.
Use `ExtensionId` for each product or plug-in. Insert a versioned
`CatalogueExtension` with its own ordered languages, then activate the
exact version the application supports. Each language takes ordinary
FTL sources and optional corrections. Duplicate message IDs across
extensions are independent.

Use `replace` for a checked edit and `sources` to save the complete set,
including inactive versions. See the [extension guide](https://github.com/greluc/flieder/blob/v0.11.3/docs/fluent-extensions.md)
and the runnable example on `CatalogueExtensions`.

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for this crate.
