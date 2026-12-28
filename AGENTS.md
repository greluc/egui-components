# Flieder UI working rules

Read [the contribution guide](CONTRIBUTING.md) and [component contract](docs/components.md).
Check [development](docs/development.md) and [design](docs/design/README.md) before UI work.
Use British English and small, focused modules. Read and follow the current [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
except Chromium-only rules. Obtain explicit owner approval for each deviation and record it in an ADR.

- Inherit workspace lints in every crate. Follow [the strict Rust checks](docs/development.md#required-rust-checks).
  Run Clippy on every target with default and all features. Never weaken a lint to pass CI.
- Use the common theme and [Fluent integration](docs/hosting.md). Keep product rules and language
  files in the consumer. Re-test its actual catalogue and palette before changing behaviour.
- Implement new or changed UI components here first, including controls needed by a single host.
  Keep product meaning and commands in the host. Extend the smallest suitable API and require a
  consumer check before adoption. Do not copy widgets or patch their behaviour in a product.
- Start with a failing public API test, implement the smallest useful component and run the complete checks.
- Use semantic roles and logical points. Accept the host's localised copy and theme. Keep state, commands,
  rendering backends, product assets, network calls and persistence in the application.
  Keep the design core independent of egui. Bundle only the optional, licensed common text faces.
- Use stable caller identities, keyboard tests and AccessKit assertions for interactive widgets.
  Confirm long copy, scaling, all four modes and disabled states where applicable.
- Change the egui version only with an explicit compatibility review and a tested consumer.
- Sign commits with Git sign-off and a message file. Preserve contributor work. Obtain explicit
  approval for remote changes and releases. Keep release preparation separate from publication.

On the owner's PC use PowerShell 7 or later. Codex worktrees belong under
`D:\Coding\Agents\Worktrees\codex\flieder\<name>` and scratch files under
`D:\Coding\Agents\Temp\codex\<task>`. Use the corresponding agent directory for other agents.
Pass these paths to tools and remove owned scratch data after verification.
Keep the main checkout clean.
