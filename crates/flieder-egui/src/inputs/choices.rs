use egui::accesskit::Role;
use egui::{AsIdSalt, Id, Key, Label, Memory, Ui, UiBuilder};

use super::{option, roving};
use crate::LabelPosition;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RadioLayout {
    Column,
    Wrapped,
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
    pub(crate) key: K,
    pub(crate) label: &'label str,
    pub(crate) enabled: bool,
    pub(super) heading: Option<&'label str>,
}

impl<'label, K> Choice<'label, K> {
    /// Creates an available choice.
    pub const fn new(key: K, label: &'label str) -> Self {
        Self {
            key,
            label,
            enabled: true,
            heading: None,
        }
    }

    /// Places a passive group heading before this item in a combo popup.
    pub const fn heading(mut self, heading: &'label str) -> Self {
        self.heading = Some(heading);
        self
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
    pub(super) position: LabelPosition,
    pub(super) hint: Option<&'items str>,
    pub(super) items: &'items [Choice<'items, K>],
    pub(super) bridge: Bridge,
    pub(super) access: Option<Key>,
    pub(super) radio_layout: RadioLayout,
}

impl<'items, K: Copy + Eq + AsIdSalt> Choices<'items, K> {
    /// Associates the field and all options with a stable viewport-local identity.
    pub fn new(id: Id, label: &'items str, items: &'items [Choice<'items, K>]) -> Self {
        Self {
            id,
            label,
            position: LabelPosition::Above,
            hint: None,
            items,
            bridge: Bridge::default(),
            access: None,
            radio_layout: RadioLayout::Column,
        }
    }

    /// Places the caption beside the field when both fit on one line.
    pub const fn side_label(self) -> Self {
        self.label_position(LabelPosition::Beside)
    }

    /// Shares a caption layout with other controls in the same form.
    pub const fn label_position(mut self, position: LabelPosition) -> Self {
        self.position = position;
        self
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

    /// Places radio buttons side by side, wrapping whole options onto further rows.
    ///
    /// ```
    /// use egui::{Id, Ui};
    /// use flieder_egui::inputs::{Choice, Choices};
    ///
    /// fn tool(ui: &mut Ui, current: u8) -> Option<u8> {
    ///     let tools = [Choice::new(0, "Select"), Choice::new(1, "Measure")];
    ///     Choices::new(Id::unique("tool"), "Tool", &tools).radio_wrapped(ui, current)
    /// }
    /// ```
    #[must_use]
    pub fn radio_wrapped(mut self, ui: &mut Ui, selected: K) -> Option<K> {
        self.radio_layout = RadioLayout::Wrapped;
        self.radio(ui, selected)
    }

    /// Shows a single keyboard stop where arrows move and select together.
    #[must_use]
    pub fn radio(self, ui: &mut Ui, selected: K) -> Option<K> {
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_role(Role::RadioGroup)
            .accessibility_label(self.label);
        let result = ui.scope_builder(group, |ui| {
            ui.add(Label::new(self.label).wrap());
            let draw = |ui: &mut Ui| self.choose(ui, selected, Role::RadioButton);
            match self.radio_layout {
                RadioLayout::Column => draw(ui),
                RadioLayout::Wrapped => ui.horizontal_wrapped(draw).inner,
            }
        });
        ui.ctx().accesskit_node_builder(result.response.id, |node| {
            node.set_bounds(crate::accesskit_bounds(result.response.rect));
        });
        result.inner
    }

    pub(super) fn choose(&self, ui: &mut Ui, selected: K, role: Role) -> Option<K> {
        let previous = ui.memory(Memory::focused);
        let active = roving::current(ui, self, Some(selected), role)?;
        let activated = option::show(ui, self, role, active, selected);
        activated.or_else(|| {
            let target = self.id.with(active.key);
            (active.enabled
                && active.key != selected
                && previous != Some(target)
                && ui.memory(|mem| mem.has_focus(target)))
            .then_some(active.key)
        })
    }
}
