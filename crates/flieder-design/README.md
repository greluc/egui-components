# flieder-design

Use the dependency-free default profile, colour and language contracts without an egui renderer.
Flieder UI 0.12.0 uses the shared workspace palette and desktop control sizes
until touch is confirmed. Keep the saved theme and size preference separate
from the current device report. Theme files retain support for schemas 1 and 2.

```toml
[dependencies]
flieder-design = { version = "=0.12.0", features = ["theme-file"] }
```

Enable `theme-file` for [local TOML themes](examples/harbour.theme.toml).
Load the selected path with `ThemeFile::load` or use `ThemeFile::parse`
for host-managed sources. A candidate is available only after resolving
and validating all four modes. Keep the existing theme on failure.

For editing, open a [portable document](examples/extended.theme.toml).
Register a `ThemeExtension` with `ThemeRegistry` to validate your own
namespace. A common edit preserves the other applications' data.

```rust
# #[cfg(feature = "theme-file")]
# {
use flieder_design::{Rgb, ThemeDocument};

let source = br##"
schema = 2
id = "coast"
name = "Coast"
accent = "#008478"
"##;
let mut document = ThemeDocument::parse(source)?;
document.set_accent(Rgb::SKY)?;
let saved = document.to_toml()?;
let reopened = ThemeDocument::parse(saved.as_bytes())?;
assert_eq!(reopened.theme().id(), "coast");
assert_eq!(reopened.theme().accent(), Rgb::SKY);
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Error markers

Call `Palette::error_marker()` on the resolved palette. When it returns a
pair, use its `ink` on its opaque `fill` for the cross beside a correction
or for the entire short error label. Keep the correction itself in
`Palette::error` on the ordinary surface. A different error ink, a brand
palette or a mode other than light high contrast leaves the pair absent.
Honour forced system colours first.

## Publication layout

Use [`document::Heading` and `document::TABLE`](https://github.com/greluc/flieder/blob/v0.12.0/crates/flieder-design/src/document.rs) for print
measurements in points, in portrait or landscape. Apply
`Heading::Contents.spacing().at_page_start()` at the top of a contents page.
Convert `TABLE.rule` (0.75 pt) once at output and keep at least 0.25 mm.

For a calibrated drawing or a full-size template, use
[`document::SHEET_TITLE`](https://github.com/greluc/flieder/blob/v0.12.0/crates/flieder-design/src/document/sheet_title.rs). The single semibold
line and its gap occupy `SHEET_TITLE.height_mm()` within the fixed
`reserved_mm`. Keep the drawing at its original scale. Use
`Heading::Title.spacing()` for prose and lists.

Use `Mode::document_heading()` on paper and `Rgb::LIME` on violet covers.
Resolve the header, text, row backgrounds and divider with
`Mode::document_table()`. Start `row(index)` at zero and continue counting
data rows across page breaks. Skip repeated header rows.

The [design system](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/README.md) defines role semantics and host responsibilities.
All Flieder UI crates follow the [same development checks](https://github.com/greluc/flieder/blob/v0.12.0/docs/development.md).
Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for this crate.
