# Development and verification

Follow [AGENTS.md](../AGENTS.md), the [contribution guide](../CONTRIBUTING.md)
and [decisions](adr/README.md). [Component checks](../.github/workflows/ci.yml)
run the same Rust checks locally documented in CONTRIBUTING on Windows and Linux.

## Common repository standard

| Entry point | Shared requirement | Project-specific responsibility |
| --- | --- | --- |
| `AGENTS.md` | Give the reading order, scope, approvals, paths and checks. Point other agents to the maintained rules. | Retain protected text, licence lists and local evidence rules. |
| `README.md`, `CONTRIBUTING.md` | Link development, design, decisions, security, testing and release procedures. | Keep project terminology, language and issue requirements. |
| `docs/development.md` | List reproducible local commands, the CI equivalents and evidence gaps. | Use the existing task runner, supported targets, vendor policy and coverage gates. |
| `docs/adr/` | Record the agreed target, affected contracts, implementation status and rollback. | Map requirements and preserve earlier decisions. |
| Rust | Edition 2024, stable pin, declared minimum, locked dependencies, formatting, Clippy and tested public contracts. | Verify the actual toolchain on each project. Keep the core and Fluent usable on 1.99.0 and the adapter on 1.100.0. |
| Workflows | Pin actions by full revision, minimise permissions, avoid retained checkout credentials, use timeouts and show failures on each platform. | Keep packaging, platform, supply-chain, CLA and signature checks where required. |
| Review | Signed commits, Git-generated DCO, model attribution, file-based messages and explicit remote approval. | Record exact tested revisions. An unfinished platform check stays open. |

Use the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
afresh for Rust work. Exclude Chromium-only rules. Keep library APIs in leaf modules
and avoid exposing toolkit types from the design core. Use a failing public test
for each independent change. Test both the default feature set and the optional
font feature. The [design system](design/README.md) supplies the compatibility matrix.

For each changed component record the host, renderer, fonts, language, DPI, mode,
keyboard and pointer paths, focus, disabled controls and AccessKit output.
Check clipped focus outlines and narrow labels at 150% and 200%. Report native
screen-reader evidence independently from a headless tree test. Keep service,
game and hardware access outside the library checks.

## Required Rust checks

Each package inherits the workspace lints in [Cargo.toml](../Cargo.toml).
Keep `unsafe_code` forbidden and documentation, unused results, redundant
qualification and unintended public exports checked. Rustdoc rejects broken
and private links, invalid Rust examples and bare URLs. Both default and full
features run with Clippy `all`, `pedantic`, `nursery` and warnings denied.
The named restrictions cover panics, unchecked indexing, debug output, missing
assertion context, unfinished code and undocumented suppression.

Read the linked Google guide at the start of Rust work. Review leaf modules,
imports, naming, borrowing, fallible constructors, documentation and tests
manually. Formatting and Clippy cannot verify every rule. Prefer a local fix.
If an exceptional lint expectation is essential, use a narrow `#[expect]`
with a reason. Any departure from the guide requires prior owner approval
for that specific case and an ADR. Never reduce checks to admit a dependency.

Use the [integration guide](hosting.md) for the application boundary.
