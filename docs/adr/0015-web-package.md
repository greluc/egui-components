# 0015 — Distribute the Rust browser binding with Flieder UI

The owner selected all four libraries for the 0.10.0 release candidate.
This supersedes only the workspace restriction in
[0014](0014-web-input.md). The input rules and lifetime contract stand.

## Decision

Publish `flieder-web` separately from the native host, with an exact
dependency on the matching `flieder-design`. The two adapters and Fluent
stay independent. Keep DOM dependencies and the public binding on
`wasm32`. Build the hosted API documentation for that target.

## Compatibility and adoption

A Rust browser application can replace its local path with the registry
pin after verifying the package. Keep the existing entry point and
hold one binding per root. Static pages use the generated offline script.
The CSS, fonts and standalone assets remain in the release tree. Update
them together. Recheck device changes, keyboard input and page restoration
in the [browser matrix](../design/verification.md#browser-input-in-rust).

## Rollback

Detach the binding and restore the previously verified dependency set,
lockfile and offline assets together. Leave desktop sizes in place when
input capabilities are unknown. Preserve the user's saved density.
