# Flieder

Flieder is the design system by **greluc** for **LucWerk** projects.
The [artwork collection](brand/marks/README.md) includes both identities.
Flieder UI supplies Rust libraries for applications across brands.
[Design D](docs/design/workspaces.md) gives all applications horizontal
navigation, a shared selection across views and a responsive inspector.
Dark pairs lime actions with slate surfaces. Light uses violet on white.
Controls start at [desktop size](docs/design/density.md). Only confirmed
touch input enables the larger targets in the
[desktop and web examples](docs/design/verification.md#shared-workspaces).
Flieder UI 0.11.3 restores keyboard focus to the collection when you
return from a narrow inspector. The active row or cell keeps its position
after scrolling the preview or resizing the workspace. See the
[migration guide](docs/design/verification.md#flieder-ui-0113).
Refresh [publication styles](documents/site/README.md#reuse-headings-and-tables)
and their token sheet together when updating offline documents.
Applications using egui can offer [personal themes](docs/hosting.md#personal-themes),
including user-created packs, while sharing the same controls and interaction rules.
See the [egui theme guide](docs/design/personal-themes.md) for the
Spurwerk role mapping and migration from earlier versions.
See [files and corrections](docs/files.md), [control sizes and sample
windows](docs/design/density.md) and [host acceptance](docs/design/host-acceptance.md)
for examples and verification results.

**Flieder UI 0.8.0** adds [responsive fields](docs/fields.md),
[weighted tables](docs/design/collections.md#divide-the-width-and-describe-selection),
[reading and suggestion controls](docs/reading-editors.md) and
[separate slider steps](docs/tracks.md). Check [action widths and dialog
layout](docs/action-layout.md) before [upgrading](docs/design/verification.md#flieder-ui-080).

**Flieder UI 0.7.0** updates the greluc preset across all four modes.
Personal accents and theme files keep their colours. Retain the chosen
theme ID and [check bundled brand palettes](docs/design/verification.md#violet-and-lime)
when upgrading.

**Flieder UI 0.6.0** adds [host-managed fields](docs/design/inputs.md#fields-in-a-host-managed-window),
compact [scrollable menus](docs/design/navigation.md), optional cancellation
of overlapping shortcut presses and [desktop controls](crates/flieder-egui/README.md#desktop-composition)
for indexed tables, virtual reports, previews and counted progress.
See the [upgrade checks](docs/design/verification.md#flieder-ui-060).

**Flieder UI 0.5.1** adds [scrollable explanations](docs/design/disabled-commands.md)
for disabled menu commands when their tooltips cannot fit. See the
[upgrade checks](docs/design/verification.md#flieder-ui-051).

**Flieder UI 0.5.0** added [editable forms](docs/design/form-dialog.md),
[shortcut recording and search](docs/design/shortcut-settings.md),
[settings and feedback](docs/design/settings-and-feedback.md) and
[cell navigation](docs/design/collection-selection.md#cell-navigation-and-row-names).
See the [migration checks](docs/design/verification.md#flieder-ui-050)
before updating a host. The [offline print example](web/print.html)
uses the separate web styles.

Flieder UI 0.4.0 introduced [portable themes](docs/portable-themes.md)
and [Fluent extensions](docs/fluent-extensions.md). A theme editor can change
its own settings while preserving other applications' data. See the
[consumer checks](docs/design/portable-acceptance.md) before adoption.
The [0.3.0 release](https://github.com/greluc/flieder/tree/v0.3.0) reads
schema 1 themes. Keep a compatible copy for those readers.

Apps and websites start in **System**. They use **Dark** when the platform
supplies no colour scheme. Dark is also the starting edition for templates,
signatures and PDF exports. You can choose a light edition for paper.

## Start with the medium

| I want to… | Start here |
| --- | --- |
| Choose a logo | [greluc and LucWerk artwork](brand/marks/README.md) · [Examples and downloads](web/index.html#marks) |
| Read the brand handbook | [Dark handbook](brand/greluc.pdf) · [Light print edition](brand/greluc-light.pdf) · [Markdown source](brand/handbook.md) · [Editorial workflow](brand/README.md) |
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
| [flieder-web](crates/flieder-web/) | 1.100.0 | Browser input in an existing Rust/WebAssembly module |

For web applications, see [Rust host integration](crates/flieder-web/README.md)
and [standalone pages](web/README.md#resolve-control-size). A Rust host
uses its own entry point. The offline pages embed the browser binding.

Pin the Flieder crates you use to the same version.
The egui adapter brings in the design core and, with `fluent`, the localisation
runtime. This example uses the host's Noto Sans faces. Add `noto-sans`
if Flieder supplies them.

```toml
[dependencies]
egui = { version = "=0.38.1", default-features = false }
flieder-egui = { version = "=0.11.3", features = ["fluent", "theme-file", "icons", "tiles"] }
egui_tiles = { version = "=0.19.0", default-features = false }
```

Enable [`tiles` independently of `dock`](docs/design/integrations.md#adoption)
for fixed panes or panels with host-drawn headers and splitters. The
[responsive menu bar](docs/design/navigation.md), [external table selection](docs/design/collection-selection.md)
and `density_picker::preview` need no optional features. To try fixed panes
in Studio, run the example from the workspace root.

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
See [artwork and font notices](brand/marks/README.md#source-and-reuse) for
greluc and LucWerk. Agree use of the identities with the owner.
