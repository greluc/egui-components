//! Bind one Flieder root to its own window's current input devices.

use std::cell::Cell;
use std::rc::Rc;

use flieder_design::Capabilities;
use wasm_bindgen::prelude::{Closure, JsCast, JsValue};
use web_sys::{Element, HtmlSelectElement, MediaQueryList, PointerEvent, Window};

use super::listener::Listener;
use super::picker;
use super::report::Pointers;

struct State {
    root: Element,
    window: Window,
    picker: Option<HtmlSelectElement>,
    fine: Option<MediaQueryList>,
    coarse: Option<MediaQueryList>,
    direct: Cell<bool>,
    pending: Cell<Option<i32>>,
}

impl State {
    fn apply(&self) -> Result<(), JsValue> {
        let pointers = Pointers {
            fine: self.fine.as_ref().is_some_and(MediaQueryList::matches),
            coarse: self.coarse.as_ref().is_some_and(MediaQueryList::matches),
        };
        let devices = pointers.capabilities(
            self.window.navigator().max_touch_points(),
            self.direct.get(),
        );
        let value = match devices {
            Capabilities::Precise => "precise",
            Capabilities::Touch => "touch",
            Capabilities::Hybrid => "hybrid",
            Capabilities::Unknown => "unknown",
            _ => return Err(JsValue::from_str("unsupported input capabilities")),
        };
        self.root.set_attribute("data-input", value)?;
        if let Some(picker) = &self.picker {
            picker::update(&self.root, picker, devices);
        }
        Ok(())
    }

    fn cancel(&self) -> Result<(), JsValue> {
        if let Some(frame) = self.pending.take() {
            self.window.cancel_animation_frame(frame)?;
        }
        Ok(())
    }

    fn refresh(&self) -> Result<(), JsValue> {
        self.cancel()?;
        self.direct.set(false);
        self.apply()
    }
}

/// Keeps one root synchronised until the binding is dropped.
#[must_use = "dropping the binding removes its listeners"]
pub struct InputBinding {
    listeners: Vec<Listener>,
    state: Rc<State>,
    frame: Closure<dyn Fn() -> Result<(), JsValue>>,
}

impl Drop for InputBinding {
    fn drop(&mut self) {
        self.listeners.clear();
        if let Err(error) = self.state.cancel() {
            web_sys::console::error_1(&error);
        }
        if let Err(error) = self.state.root.remove_attribute("data-input") {
            web_sys::console::error_1(&error);
        }
        if let Some(picker) = &self.state.picker {
            picker::update(&self.state.root, picker, Capabilities::Unknown);
        }
    }
}

/// Tracks confirmed input on a root for the lifetime of the returned binding.
///
/// # Errors
/// Returns the browser error if the window or event bindings are unavailable.
pub fn attach(root: &Element) -> Result<InputBinding, JsValue> {
    bind(root, None)
}

/// Tracks confirmed input and synchronises a size picker with the saved preference.
///
/// # Errors
/// Returns the browser error if the window or event bindings are unavailable.
pub fn attach_with_picker(
    root: &Element,
    picker: &HtmlSelectElement,
) -> Result<InputBinding, JsValue> {
    bind(root, Some(picker.clone()))
}

fn bind(root: &Element, picker: Option<HtmlSelectElement>) -> Result<InputBinding, JsValue> {
    let window = root
        .owner_document()
        .and_then(|doc| doc.default_view())
        .ok_or("missing Flieder window")?;
    let state = Rc::new(State {
        root: root.clone(),
        fine: window.match_media("(any-pointer: fine)")?,
        coarse: window.match_media("(any-pointer: coarse)")?,
        window,
        picker,
        direct: Cell::new(false),
        pending: Cell::new(None),
    });
    let paint = Rc::clone(&state);
    let mut binding = InputBinding {
        listeners: Vec::new(),
        state,
        frame: Closure::<dyn Fn() -> Result<(), JsValue>>::new(move || {
            paint.pending.set(None);
            paint.direct.set(true);
            paint.apply()
        }),
    };
    binding.listen()?;
    binding.state.apply()?;
    Ok(binding)
}

impl InputBinding {
    fn listen(&mut self) -> Result<(), JsValue> {
        for name in ["focus", "pageshow"] {
            let state = Rc::clone(&self.state);
            self.listeners
                .push(Listener::new(&self.state.window, name, false, move |_| {
                    state.refresh()
                })?);
        }
        if let Some(coarse) = &self.state.coarse {
            let state = Rc::clone(&self.state);
            self.listeners
                .push(Listener::new(coarse, "change", false, move |_| {
                    state.refresh()
                })?);
        }
        if let Some(fine) = &self.state.fine {
            let state = Rc::clone(&self.state);
            self.listeners
                .push(Listener::new(fine, "change", false, move |_| {
                    state.apply()
                })?);
        }
        if let Some(picker) = &self.state.picker {
            let field = picker.clone();
            let root = self.state.root.clone();
            self.listeners
                .push(Listener::new(picker, "change", false, move |_| {
                    root.set_attribute("data-density", &field.value())
                })?);
        }
        let state = Rc::clone(&self.state);
        let frame = self.frame.as_ref().clone();
        self.listeners.push(Listener::new(
            &self.state.root,
            "pointerup",
            true,
            move |event| {
                if event.is_trusted()
                    && event
                        .dyn_ref::<PointerEvent>()
                        .is_some_and(|pointer| pointer.pointer_type() == "touch")
                    && !state.direct.get()
                    && state.pending.get().is_none()
                {
                    // Commit the gesture on the target that received the press.
                    state.pending.set(Some(
                        state
                            .window
                            .request_animation_frame(frame.unchecked_ref())?,
                    ));
                }
                Ok(())
            },
        )?);
        Ok(())
    }
}
