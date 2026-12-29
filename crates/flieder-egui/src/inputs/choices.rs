use egui::accesskit::{Role, Toggled};
use egui::{AsIdSalt, Checkbox, Id, Key, Label, Memory, Ui, UiBuilder};
use flieder_design::ControlRole;

use super::{option, roving};
use crate::{ControlLayout, ViewTheme};

/// Shows a two-state or mixed checkbox and returns the requested binary state.
#[must_use]
pub fn check(ui: &mut Ui, id: Id, label: &str, state: Toggled) -> Option<bool> {
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        let layout = ControlLayout::new(ui, ControlRole::Action);
        ui.spacing_mut().interact_size = layout.minimum;
        ui.style_mut().override_font_id = Some(layout.font);
        let mut checked = state == Toggled::True;
        let response =
            ui.add(Checkbox::new(&mut checked, label).indeterminate(state == Toggled::Mixed));
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_toggled(state));
        if response.has_focus() {
            ViewTheme::paint_focus(
                ui,
                &response,
                ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
            );
        }
        response.changed().then_some(checked)
    })
    .inner
}

/// How a platform receives the current value of a closed combo box.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Bridge {
    /// Use the field's accessible value.
    Native,
    /// Also expose the current item as a selected child for AT-SPI.
    AtSpi,
}

impl Default for Bridge {
    fn default() -> Self {
        if cfg!(target_os = "linux") {
            Self::AtSpi
        } else {
            Self::Native
        }
    }
}

/// One localised value with a stable host key.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Choice<'label, K> {
    pub(super) key: K,
    pub(super) label: &'label str,
    pub(super) enabled: bool,
}

impl<'label, K> Choice<'label, K> {
    /// Creates an available choice.
    pub const fn new(key: K, label: &'label str) -> Self {
        Self {
            key,
            label,
            enabled: true,
        }
    }

    /// Retains a visible but unavailable choice.
    pub const fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

/// A labelled group of choices with distinct keys.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Choices<'items, K> {
    pub(super) id: Id,
    pub(super) label: &'items str,
    pub(super) hint: Option<&'items str>,
    pub(super) items: &'items [Choice<'items, K>],
    pub(super) bridge: Bridge,
    pub(super) access: Option<Key>,
}

impl<'items, K: Copy + Eq + AsIdSalt> Choices<'items, K> {
    /// Associates the field and all options with a stable viewport-local identity.
    pub fn new(id: Id, label: &'items str, items: &'items [Choice<'items, K>]) -> Self {
        Self {
            id,
            label,
            hint: None,
            items,
            bridge: Bridge::default(),
            access: None,
        }
    }

    /// Shows a localised hint below the combo box and in its accessible description.
    pub const fn with_hint(mut self, hint: Option<&'items str>) -> Self {
        self.hint = hint;
        self
    }

    /// Selects the accessibility bridge explicitly for a custom host.
    pub const fn bridge(mut self, bridge: Bridge) -> Self {
        self.bridge = bridge;
        self
    }

    /// Assigns a localised Alt access key for opening the combo box.
    pub const fn access_key(mut self, key: Key) -> Self {
        self.access = Some(key);
        self
    }

    /// Shows a single keyboard stop where arrows move and select together.
    #[must_use]
    pub fn radio(self, ui: &mut Ui, selected: K) -> Option<K> {
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_role(Role::RadioGroup)
            .accessibility_label(self.label);
        ui.scope_builder(group, |ui| {
            ui.add(Label::new(self.label).wrap());
            let previous = ui.memory(Memory::focused);
            let active = roving::current(ui, &self, selected, Role::RadioButton)?;
            let activated = option::show(ui, &self, Role::RadioButton, active, selected);
            activated.or_else(|| {
                let target = self.id.with(active.key);
                (active.enabled
                    && active.key != selected
                    && previous != Some(target)
                    && ui.memory(|mem| mem.has_focus(target)))
                .then_some(active.key)
            })
        })
        .inner
    }
}
