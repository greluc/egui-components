use wasm_bindgen::prelude::{Closure, JsCast, JsValue};
use web_sys::{Event, EventTarget};

type Callback = Closure<dyn Fn(Event) -> Result<(), JsValue>>;

/// Keeps the exact callback and phase required for removal.
pub(super) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Callback,
    capture: bool,
}

impl Listener {
    pub(super) fn new(
        target: &EventTarget,
        name: &'static str,
        capture: bool,
        handler: impl Fn(Event) -> Result<(), JsValue> + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Callback::new(handler);
        target.add_event_listener_with_callback_and_bool(
            name,
            callback.as_ref().unchecked_ref(),
            capture,
        )?;
        Ok(Self {
            target: target.clone(),
            name,
            callback,
            capture,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        if let Err(error) = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_ref().unchecked_ref(),
            self.capture,
        ) {
            web_sys::console::error_1(&error);
        }
    }
}
