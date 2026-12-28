# Flieder UI

Flieder UI is an independent Rust design system for desktop applications.
It provides themes, Fluent localisation and accessible controls for egui 0.38.1.
The [design system](docs/design/README.md) defines four modes, a deep violet
profile, team defaults and the boundary between the library and each host.

| Package | Minimum Rust | Responsibility |
| --- | --- | --- |
| [flieder-design](crates/flieder-design/) | 1.99.0 | Dependency-free colour roles, contrast, mode resolution, profiles and typed language keys |
| [flieder-i18n](crates/flieder-i18n/) | 1.99.0 | Thread-safe Fluent bundles, fallbacks, attributes and validated labels |
| [flieder-egui](crates/flieder-egui/) | 1.100.0 | egui styles, keyboard actions, theme and mode pickers, accessible notices and optional Noto Sans |

## Themes and Fluent

Desktop applications use the `fluent` feature to share the catalogue runtime.
Enable `noto-sans` for the shared Regular and SemiBold UI faces.

```toml
[dependencies]
flieder-egui = { version = "=0.1.0", features = ["fluent", "noto-sans"] }
```

A translation tool can use `flieder-i18n` without linking egui. See the [integration guide](docs/hosting.md)
for product overrides and the [design contract](docs/design/README.md) for contrast.

Start with the [Flieder UI adapter and examples](crates/flieder-egui/README.md).
Cargo package names use hyphens. The corresponding Rust modules are
`flieder_design`, `flieder_i18n` and `flieder_egui`. Import `flieder_egui::design`
and `flieder_egui::i18n` to use the re-exports from the adapter.

See the [component contract](docs/components.md), [decisions](docs/adr/README.md),
[development checks](docs/development.md), [contribution guide](CONTRIBUTING.md),
[changes](CHANGELOG.md) and [release process](docs/release.md).
Report problems using the [security policy](SECURITY.md) or public issue forms as appropriate.

## Licence

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for the code.
The optional [Noto Sans assets](crates/flieder-egui/assets/noto-sans/README.md) retain their own
[Open Font License](crates/flieder-egui/assets/noto-sans/OFL.txt).
