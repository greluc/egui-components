# 0014 — Resolve web input in Rust and WebAssembly

The owner selected Rust and WebAssembly for browser touch detection.
The [input policy](0013-touch.md), stored preferences, CSS sizes and
[Design D](0012-design-d.md) remain in force.

## Decision

Keep browser device reports, trusted pointer events, device changes and
picker synchronisation in [flieder-web](../../crates/flieder-web/).
Resolve sizes with the design core. A positive touch-point count with a
coarse pointer confirms availability. A trusted touch release can also
confirm it for the next frame. Reassess on window focus, page restoration
and changes to the coarse pointer report. Unconfirmed input defaults to
desktop sizes.

A Rust host attaches the binding from its own entry point and owns its
lifetime. It uses its existing module and security policy. Standalone
pages use the same Rust implementation in a generated offline bundle.
The browser bindings, synchronous loader and manual desktop picker fallback
are JavaScript. Only Rust decides whether touch is available.

## Compatibility and distribution

Keep the `fliederInput(root, picker)` call and the `data-input` and
`data-density` attributes. The call returns a function to detach the
binding. If WebAssembly cannot run or the browser refuses device queries,
standalone pages retain desktop controls. Do not relax a host's policy
for the adapter. The original workspace-only restriction is superseded by
[0015](0015-web-package.md). The native libraries have no new browser
dependencies.

## Verification and rollback

Rebuild and [check the bundle](../../web/README.md#rebuild-the-offline-adapter)
with the pinned tools. Check the gallery, articles, slides and a host
with its own Rust entry point. Test desktop, direct contact, hybrid
devices, denied access and removal. To roll back, detach the binding and
restore the previous approved web assets and exports together. Preserve
the host's preferences.
