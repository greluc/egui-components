# Flieder

Flieder is the design system for **greluc**. Flieder UI supplies the Rust
libraries for applications across brands. Violet is the greluc default.
Applications using egui can offer [personal themes](docs/hosting.md#personal-themes),
including user-created packs, while sharing the same controls and interaction rules.
See the [egui theme guide](docs/design/personal-themes.md) for the 0.3.0
API, the Spurwerk role mapping and the migration from 0.2.0.
See [files and corrections](docs/files.md), [control sizes and sample
windows](docs/design/density.md) and [host acceptance](docs/design/host-acceptance.md)
for examples and verification results.

The source after 0.3.0 adds [portable themes](docs/portable-themes.md)
and [Fluent extensions](docs/fluent-extensions.md). Each application can
edit its own data and keep contributions from other applications intact.
See the [consumer checks](docs/design/portable-acceptance.md) before adoption.

Apps and websites start in **System**. They use **Dark** when the platform
supplies no colour scheme. Dark is also the starting edition for templates,
signatures and PDF exports. You can choose a light edition for paper.

## Start with the medium

| I want to… | Start here |
| --- | --- |
| Understand greluc | [Dark handbook](brand/greluc.pdf) · [Light print edition](brand/greluc-light.pdf) · [Markdown source](brand/handbook.md) · [Editorial workflow](brand/README.md) |
| Design a screen | [System rules](docs/design/README.md) · [Components](docs/components.md) · [Standards and decisions](docs/design/research.md) |
| Try a form with touch, keyboard or a pointer | [Interactive gallery](web/index.html) · [CSS and integration](web/README.md) |
| Implement another platform | [Portable tokens](tokens/README.md) · [DTCG JSON](tokens/flieder.tokens.json) · [Tabler artwork](icons/README.md) |
| Prepare slides | [PowerPoint, Impress and HTML](presentations/README.md) · [Open the standalone deck](presentations/standalone.html) |
| Write a report, technical reference or user guide | [Word, Writer, Markdown and PDF](documents/README.md) · [HTML and XML](documents/site/README.md) |
| Prepare drawings or connection diagrams | [A4 and A3 sheets for TechDraw, CAD, Draw and print](drawings/README.md) |
| Sign email | [HTML and plain text](email/README.md) |
| Integrate and verify an application | [Host guide](docs/hosting.md) · [egui coverage](docs/design/egui.md) · [Evidence and migration](docs/design/verification.md) |

Use the checked-in assets directly. Open local HTML files from the complete
checkout to retain relative links, fonts and licences. Keep release approval
and the host's accessibility checks separate from adoption of these examples.

## Flieder UI

| Package | Minimum Rust | Responsibility |
| --- | --- | --- |
| [flieder-design](crates/flieder-design/) | 1.99.0 | Dependency-free default design roles and optional TOML theme files |
| [flieder-i18n](crates/flieder-i18n/) | 1.99.0 | Thread-safe Fluent bundles, fallbacks, attributes and validated labels |
| [flieder-egui](crates/flieder-egui/) | 1.100.0 | egui 0.38.1 styling, controls, announcements, responsive panes, optional icons and Noto Sans |
| [flieder-egui-integrations](crates/flieder-egui-integrations/) | 1.100.0 | Opt-in adapters and local [native studio](docs/design/integrations.md), outside registry publication |

Pin the three registry crates to the same release. The adapter brings in
the design core and, with `fluent`, the localisation runtime.
This configuration for 0.3.0 assumes the application already supplies Noto Sans.
Otherwise add `noto-sans`. Omit `dock` and `icons` if unused.

```toml
[dependencies]
flieder-egui = { version = "=0.3.0", features = ["fluent", "theme-file", "icons", "dock"] }
```

The [source checkout after 0.3.0](docs/design/integrations.md#adoption)
adds an independent `tiles` feature to `flieder-egui`. Use it for fixed
panes or panels with your own headers and splitters. To try the fixed
panes in Studio, run the example from the workspace root.

```powershell
cargo run --locked -p flieder-egui-integrations --features studio --example studio
```

Start with [the adapter examples](crates/flieder-egui/README.md).
`flieder_egui::design` and `flieder_egui::i18n` provide the shared contracts.
A translator or token tool can use the underlying crates independently.

See [decisions](docs/adr/README.md), [development](docs/development.md),
[contributing](CONTRIBUTING.md), [changes](CHANGELOG.md) and [releases](docs/release.md).
Report problems using the [security policy](SECURITY.md) or public issue forms as appropriate.

## Licence

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for the code.
Retain the [Noto Sans licence](crates/flieder-egui/assets/noto-sans/OFL.txt)
and [Tabler notice](crates/flieder-egui/assets/tabler/LICENSE) with those assets.
