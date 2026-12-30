# Release checklist

1. Review the public API, MSRV, egui version and behaviour changes. Record the
   required application changes and select a semantic version. Update the manifest,
   lockfile, examples and changelog in a reviewed change.
2. Run [local checks](../CONTRIBUTING.md) and require green Windows and Linux CI.
   Verify the exact signed commit, DCO sign-off and full 64-digit revision.
   Run the consumer's matching regression, keyboard, accessibility and rendering
   checks against that revision. Record outstanding platform gaps.
3. Review the package file list with `cargo package --locked --list -p <package>`. Check each workspace member separately. Include the code licences
   and the font licence wherever the fonts ship. Exclude the unpublished
   integration host from registry distribution. Verify
   the [offline bundle](../web/README.md#rebuild-the-offline-adapter)
   separately from Cargo packages. Review the dependency-free
   core, then the Fluent runtime, the egui adapter and the browser binding.
   Check the [WebAssembly target](development.md#webassembly-checks)
   and the matching documentation target for `flieder-web`.
   Verify package names and exact registry versions
   before changing publication settings. Obtain explicit owner approval for the version, commit and
   distribution channel before creating a signed tag or release.
4. Record the tag, source digest, tests and consumer pins. Consumers update their
   lockfiles independently. Roll back by restoring the previous tested pin.
   Publish only to crates.io from the approved clean revision. Use
   `cargo publish --locked --workspace --exclude flieder-egui-integrations --registry crates-io --dry-run` to
   verify all four packages together. Publish `flieder-design` first, then
   `flieder-i18n`, `flieder-egui` and `flieder-web`. Check that exact pins
   resolve from the index and verify each registry checksum before
   updating consumers.
