# Flieder input for Rust web applications

Use `flieder-web` from an existing Rust/WebAssembly application to detect
confirmed touch input. It requires Rust 1.100 or later. The DOM bindings
are available on `wasm32`. The library makes no network requests and
leaves the application entry point to the host.

## Integrate a host

Keep the host's `wasm-bindgen` CLI and crate versions aligned. Pin other
direct Flieder dependencies to the same release.

```toml
[target.'cfg(target_arch = "wasm32")'.dependencies]
flieder-web = "=0.11.2"
wasm-bindgen = "=0.2.131"
web-sys = { version = "=0.3.108", features = ["Element"] }
```

Load [tokens.css](https://github.com/greluc/flieder/blob/v0.11.2/web/tokens.css) and [flieder.css](https://github.com/greluc/flieder/blob/v0.11.2/web/flieder.css)
in order. Use the same revision for both. Remove unconditional touch sizes
from host styles. Restore the user's `data-density` on the `.flieder` element
before mounting. Leave `data-input` unset.

For [document tables](https://github.com/greluc/flieder/blob/v0.11.2/documents/site/README.md#reuse-headings-and-tables),
refresh `publication.css` together with `tokens.css` or `tokens-radio.css`
from the same tag. The host supplies these files separately from the crate.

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
place. The standalone [input.js](https://github.com/greluc/flieder/blob/v0.11.2/web/input.js) is for pages without
their own Wasm module. Loading both would give the root two owners.

To include a native size selector, enable the `HtmlSelectElement` feature
of `web-sys` and call `input::attach_with_picker(&root, &picker)` instead.
Supply localised labels for `automatic`, `comfortable`, `compact` and
`touch`. Start with the Touch option disabled. The binding maintains
availability and the displayed selection. Persist only user changes.

## Check the integration

Use the [input matrix](https://github.com/greluc/flieder/blob/v0.11.2/web/README.md#resolve-control-size). Confirm that
keyboard input still works in each supported language and that switching
devices preserves saved choices. Test one module per page, independent
roots, disconnection, remounting and a page where Wasm is unavailable.
Check actual hardware and assistive technology before product adoption.

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for this crate.
