//! Synchronous browser binding for the standalone Flieder pages.

#![cfg(target_arch = "wasm32")]

use flieder_web::input::{self, InputBinding};
use wasm_bindgen::prelude::{JsValue, wasm_bindgen};
use web_sys::{Element, HtmlSelectElement};

/// Owns the root listeners until the page releases the binding.
#[wasm_bindgen]
pub struct Controls {
    _binding: InputBinding,
}

/// Attaches the input adapter to a page with an optional size picker.
///
/// # Errors
/// Returns a DOM error when listener registration fails.
#[wasm_bindgen]
pub fn bind(root: &Element, picker: Option<HtmlSelectElement>) -> Result<Controls, JsValue> {
    let binding = match picker {
        Some(picker) => input::attach_with_picker(root, &picker)?,
        None => input::attach(root)?,
    };
    Ok(Controls { _binding: binding })
}
