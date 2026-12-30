# flieder-design

Use the dependency-free default profile, colour and language contracts without an egui renderer.
Version 0.4.0 adds schema 2 documents with application extensions and retains
support for reading schema 1. Pin the crate in your application's manifest.

```toml
[dependencies]
flieder-design = { version = "=0.8.0", features = ["theme-file"] }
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

The [design system](https://github.com/greluc/flieder/blob/v0.8.0/docs/design/README.md) defines role semantics and host responsibilities.
All Flieder UI crates follow the [same development checks](https://github.com/greluc/flieder/blob/v0.8.0/docs/development.md).
Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for this crate.
