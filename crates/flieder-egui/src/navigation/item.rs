#[cfg(feature = "icons")]
use crate::icons::Icon;
use egui::accesskit::Role;
use egui::{AsIdSalt, Id, Key};

pub(super) fn id(parent: Id, key: impl AsIdSalt) -> Id {
    parent.with("entries").with(key)
}

/// A requested change to the host model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Event<K> {
    /// Switch the visible panel to this tab.
    Select(K),
    /// Dispatch this command.
    Activate(K),
    /// Ask the host for explicit confirmation before dispatching a destructive command.
    RequestConfirmation(K),
    /// Ask to close this document, subject to the host's unsaved-work checks.
    Close(K),
    /// Begin dragging a panel by its stable key without selecting it.
    Drag(K),
}

/// Placement and activation policy for a command in [`crate::responsive::Toolbar::commands`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    /// Reserve room for one primary action before placing frequent commands.
    Primary,
    /// Keep a full button when it fits alongside higher priorities.
    #[default]
    Frequent,
    /// Place the command in the named actions menu at every width.
    Occasional,
    /// Request explicit host confirmation from the actions menu.
    Destructive,
}

/// A borrowed, translated entry with a stable key among its siblings.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Item<'a, K> {
    pub(super) key: K,
    pub(super) priority: Priority,
    pub(super) label: &'a str,
    pub(super) kind: Kind<'a, K>,
    pub(super) enabled: bool,
    pub(super) reason: Option<Reason<'a>>,
    pub(super) shortcut: Option<&'a str>,
    pub(super) access: Option<Key>,
    pub(super) separate: bool,
    pub(super) close: Option<&'a str>,
    #[cfg(feature = "icons")]
    pub(super) icon: Option<Icon>,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Reason<'text> {
    Inline(&'text str),
    Tooltip(&'text str),
}

impl<'text> Reason<'text> {
    pub(super) const fn inline(self) -> Option<&'text str> {
        match self {
            Self::Inline(text) => Some(text),
            Self::Tooltip(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Kind<'a, K> {
    Tab,
    Command,
    Check(bool),
    Radio(bool),
    Submenu(&'a [Item<'a, K>]),
}

impl<'a, K: Copy> Item<'a, K> {
    /// Creates a command.
    pub const fn command(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            priority: Priority::Frequent,
            kind: Kind::Command,
            enabled: true,
            reason: None,
            shortcut: None,
            access: None,
            separate: false,
            close: None,
            #[cfg(feature = "icons")]
            icon: None,
        }
    }

    /// Sets toolbar placement and requires confirmation for destructive commands.
    pub const fn priority(mut self, priority: Priority) -> Self {
        self.priority = priority;
        self
    }

    /// Creates a labelled workspace or panel tab without an icon.
    pub const fn tab(key: K, label: &'a str) -> Self {
        Self {
            kind: Kind::Tab,
            ..Self::command(key, label)
        }
    }

    /// Creates a document tab with its own localised close action and Delete handling.
    pub const fn document(key: K, label: &'a str, close: &'a str) -> Self {
        Self {
            close: Some(close),
            ..Self::tab(key, label)
        }
    }

    /// Opens a named child menu.
    pub const fn submenu(key: K, label: &'a str, children: &'a [Self]) -> Self {
        Self {
            kind: Kind::Submenu(children),
            enabled: !children.is_empty(),
            ..Self::command(key, label)
        }
    }

    /// Blocks activation and skips the item unless [`super::Bar::focus_disabled`] is enabled.
    pub const fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }

    /// Disables the command and shows its localised explanation below the caption and in AccessKit.
    pub const fn disabled_with_reason(mut self, reason: &'a str) -> Self {
        self.reason = Some(Reason::Inline(reason));
        self.disabled()
    }

    /// Shows the disabled command's reason as a tooltip or offers a scrollable explanation.
    /// Use [`super::Bar::reason_actions`] for localised button names and [`super::Bar::focus_disabled`] for F1.
    pub const fn disabled_with_tooltip(mut self, reason: &'a str) -> Self {
        self.reason = Some(Reason::Tooltip(reason));
        self.disabled()
    }

    /// Creates a toggle command reflecting the host's current state.
    pub const fn check(key: K, label: &'a str, checked: bool) -> Self {
        Self {
            kind: Kind::Check(checked),
            ..Self::command(key, label)
        }
    }

    /// Creates a mutually exclusive command reflecting the host's current selection.
    pub const fn radio(key: K, label: &'a str, selected: bool) -> Self {
        Self {
            kind: Kind::Radio(selected),
            ..Self::command(key, label)
        }
    }

    /// Describes a shortcut registered by the host in platform notation.
    pub const fn shortcut(mut self, text: &'a str) -> Self {
        self.shortcut = Some(text);
        self
    }

    /// Assigns a localised mnemonic, unique within this menu.
    pub const fn access_key(mut self, key: Key) -> Self {
        self.access = Some(key);
        self
    }

    /// Separates this group from preceding commands.
    pub const fn group_start(mut self) -> Self {
        self.separate = true;
        self
    }

    /// Pairs a tab or priority command with an outline and uses the outline alone in compact toolbars.
    #[cfg(feature = "icons")]
    pub const fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub(super) const fn role(&self, parent: Role) -> Role {
        if matches!(parent, Role::Menu | Role::MenuBar) {
            match self.kind {
                Kind::Tab | Kind::Radio(_) => Role::MenuItemRadio,
                Kind::Check(_) => Role::MenuItemCheckBox,
                Kind::Command | Kind::Submenu(_) => Role::MenuItem,
            }
        } else if matches!(parent, Role::TabList) && matches!(self.kind, Kind::Tab) {
            Role::Tab
        } else {
            Role::Button
        }
    }

    pub(super) const fn event(&self) -> Option<Event<K>> {
        if !self.enabled {
            return None;
        }
        match self.kind {
            Kind::Tab => Some(Event::Select(self.key)),
            Kind::Check(_) | Kind::Radio(_) | Kind::Command => {
                if matches!(self.priority, Priority::Destructive) {
                    Some(Event::RequestConfirmation(self.key))
                } else {
                    Some(Event::Activate(self.key))
                }
            }
            Kind::Submenu(_) => None,
        }
    }
}
