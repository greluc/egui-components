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
| Rust | Edition 2024, stable pin, declared minimum, locked dependencies, formatting, Clippy and tested public contracts. | Verify the actual toolchain on each project. Keep the core and Fluent usable on 1.99.0 and the adapters on 1.100.0. |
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

## WebAssembly checks

Native builds exercise the device matrix. Compile the DOM bindings and
the standalone entry point for the browser as well. Use the repository
toolchain and the [pinned browser tools](../web/README.md#rebuild-the-offline-adapter).

```powershell
rustup target add wasm32-unknown-unknown
cargo clippy --locked -p flieder-web --target wasm32-unknown-unknown --all-targets -- -D warnings
cargo clippy --locked -p flieder-web --target wasm32-unknown-unknown --all-targets --all-features -- -D warnings
cargo doc --locked -p flieder-web --target wasm32-unknown-unknown --no-deps
rustup target add wasm32-unknown-unknown --toolchain 1.100.0
cargo +1.100.0 check --locked -p flieder-web --target wasm32-unknown-unknown --lib --example flieder_input
node web/build-input.mjs --check
```

Check the generated bundle on Windows and run the three browser suites
below. When testing a Rust host, use its existing entry point and
[retain the binding](../crates/flieder-web/README.md#integrate-a-host).
Verify desktop sizing on pages where the host forbids WebAssembly.

## Cross-media checks

Use [the adoption matrix](design/verification.md) to record the setup and
remaining native checks. Keep the approved branch and its distribution
inputs together. A local development tree may contain a newer API than the
registry package of the same version. Record the full Git object ID for
integration tests. Never publish that version over an existing release.

Use Node and the locked Rust toolchain for [token generation](../tokens/README.md).
The Windows and Linux workflow checks the JSON, CSS and both HTML signatures
against the shared tokens. It checks the [artwork](../brand/marks/README.md)
and presentation packages with the standard Python library.
For the remaining local checks, prepare Python 3.12 with the
[handbook](../brand/requirements.txt), [document](../documents/requirements.txt)
and [drawing](../drawings/requirements.txt) requirements. Use Java and the
[separate browser environment](../web/README.md#reproduce-the-checks)
to validate the publication HTML and CSS with the pinned Nu Html Checker
and run the Playwright and axe-core tests.
Use a dedicated temporary directory, including for downloaded schemas,
profiles, browser engines and any platform runtime.

```powershell
node tokens/check.mjs
node web/tests/gallery.cjs
python -B brand/test_marks.py
python -B brand/check.py brand/greluc.pdf
python -B documents/check.py
python -B -m documents.site.build --check
python -B -m documents.site.test_site
node documents/site/test_publications.cjs
python -B presentations/build.py --check
python -B -m presentations.test_templates
node presentations/test_slides.cjs
python -B drawings/check.py
python -B drawings/test_dxf.py
python -B drawings/test_layouts.py
python -B -m drawings.test_proofs
```

For print layout changes run
`python -B documents/test_flow.py --office $env:FLIEDER_SOFFICE`
with the [Writer setup](../documents/README.md#regenerate-and-verify).
It checks the heading gaps and repeating headers across page breaks.

Check affected outputs after every source change. Use the linked build
instructions for [the handbook](../brand/README.md),
[Office files](../documents/README.md), [DocBook](../documents/site/README.md),
[slides](../presentations/README.md) and [technical masters](../drawings/README.md).
In particular, regenerate the embedded screenshots and standalone HTML
deck after a visible change to the review form or slides. Render and
inspect the resulting pages as well as running structural validation.
For native desktop changes repeat the [integration tests](design/integrations.md),
including the corresponding system WebView runtime.
