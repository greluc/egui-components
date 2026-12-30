# Flieder input for Rust web applications

Use this workspace-only adapter from an existing Rust/WebAssembly application.
It requires Rust 1.100 or later. It has no application entry point and makes
no network requests. The published Flieder UI 0.9.0 packages do not contain it.

## Integrate a host

Point the path at a checked-out Flieder revision. Keep the host's
`wasm-bindgen` CLI and crate versions aligned.

```toml
[target.'cfg(target_arch = "wasm32")'.dependencies]
flieder-web = { path = "../flieder/crates/flieder-web" }
wasm-bindgen = "=0.2.131"
web-sys = { version = "=0.3.108", features = ["Element"] }
```

Load [tokens.css](../../web/tokens.css) and [flieder.css](../../web/flieder.css)
in order. Use the same revision for both. Remove unconditional touch sizes
from host styles. Restore the user's `data-density` on the `.flieder` element
before mounting. Leave `data-input` unset.

```rust
use flieder_web::input::{self, InputBinding};
use wasm_bindgen::JsValue;
use web_sys::Element;

fn mount(root: &Element) -> Result<InputBinding, JsValue> {
    input::attach(root)
}
```

Keep the returned binding in the application's state. Drop it before
remounting the same root or removing it. This releases the listeners,
cancels any pending frame and removes `data-input`. Handle a failed mount
locally so keyboard navigation and desktop sizes remain available. On
pages without permission to run WebAssembly, leave the CSS defaults in
place. The standalone [input.js](../../web/input.js) is for pages without
their own Wasm module. Loading both would give the root two owners.

To include a native size selector, enable the `HtmlSelectElement` feature
of `web-sys` and call `input::attach_with_picker(&root, &picker)` instead.
Supply localised labels for `automatic`, `comfortable`, `compact` and
`touch`. Start with the Touch option disabled. The binding maintains
availability and the displayed selection. Persist only user changes.

## Check the integration

Use the [input matrix](../../web/README.md#resolve-control-size). Confirm that
keyboard input still works in each supported language and that switching
devices preserves saved choices. Test one module per page, independent
roots, disconnection, remounting and a page where Wasm is unavailable.
Check actual hardware and assistive technology before product adoption.
