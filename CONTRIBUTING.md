# Contributing

Read the [development guide](docs/development.md). Use a topic branch and describe a concrete need in a consuming application.
Keep one responsibility per component. A new component needs a failing test,
a documented API, examples, compatibility notes and a [change fragment](changelog.d/README.md).
Follow the [code of conduct](CODE_OF_CONDUCT.md).

Use the pinned Rust toolchain, commit the lockfile and pin direct dependencies.
Run from the root with a separate build directory.

```powershell
$env:RUSTDOCFLAGS = '-D warnings'
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets
cargo test --locked --workspace --all-targets --all-features
cargo test --locked --workspace --doc --all-features
cargo doc --locked --workspace --no-deps --all-features
cargo +1.99.0 test --locked -p flieder-design -p flieder-i18n
cargo +1.100.0 check --locked --workspace --all-targets --all-features
node tokens/check.mjs
git diff --check
```

Verify changed media using the [cross-media checks](docs/development.md#cross-media-checks).
Keep source files, generated assets, licences and tests in sync.

Write Conventional Commit subjects. Explain the effect on callers in the body.
Agents add a co-author trailer with the actual model and provider address.
Use `git commit -S -s -F <message-file>` for signature and DCO sign-off.
Use `git verify-commit HEAD` and compare full SHA-256 object IDs. Include the
tested revisions, platform, commands and remaining gaps in the pull request.
Keep review and publication separate.
