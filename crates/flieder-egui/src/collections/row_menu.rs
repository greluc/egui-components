use egui::{Pos2, Rect};

/// The row and placement for a requested menu.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct RowMenu<K> {
    /// The pointed or active object's stable key.
    pub key: K,
    /// The pointer or visible part of the active row.
    pub place: MenuPlace,
}

/// Where to present a row's context menu.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum MenuPlace {
    /// The position of the secondary click or long press.
    Pointer(Pos2),
    /// The visible row bounds for keyboard or assistive activation.
    Keyboard(Rect),
}

impl MenuPlace {
    /// Returns an anchor for [`Bar::context_menu_at`](crate::navigation::Bar::context_menu_at).
    #[must_use]
    pub fn anchor(self) -> Pos2 {
        match self {
            Self::Pointer(point) => point,
            Self::Keyboard(rect) => rect.left_bottom(),
        }
    }
}
