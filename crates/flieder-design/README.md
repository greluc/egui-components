# flieder-design

Use the dependency-free default profile, colour and language contracts without an egui renderer.
Enable `theme-file` for [local TOML themes](examples/harbour.theme.toml).
Load the selected path with `ThemeFile::load` or use `ThemeFile::parse`
for host-managed sources. A candidate is available only after resolving
and validating all four modes. Keep the existing theme on failure.
The [design system](https://github.com/greluc/flieder/blob/v0.3.0/docs/design/README.md) defines role semantics and host responsibilities.
All Flieder UI crates follow the [same development checks](https://github.com/greluc/flieder/blob/v0.3.0/docs/development.md).
Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for this crate.
