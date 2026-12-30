use egui::text::CCursorRange;
use egui::text_edit::TextEditState;
use egui::{Context, Id};

/// Stable focus and selection target of the native text editor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EditorTarget {
    id: Id,
}

impl EditorTarget {
    pub(super) fn new(field: Id) -> Self {
        Self {
            id: field.with("editor"),
        }
    }

    /// Returns the ID used by the focusable control.
    #[must_use]
    pub const fn id(self) -> Id {
        self.id
    }

    /// Requests keyboard focus, including before the editor is drawn.
    pub fn request_focus(self, context: &Context) {
        context.memory_mut(|memory| memory.request_focus(self.id));
    }

    /// Checks keyboard focus independently of the field caption.
    #[must_use]
    pub fn has_focus(self, context: &Context) -> bool {
        context.input(|input| input.focused) && context.memory(|memory| memory.has_focus(self.id))
    }

    /// Returns the latest selection in Unicode scalar positions.
    #[must_use]
    pub fn selection(self, context: &Context) -> Option<CCursorRange> {
        TextEditState::load(context, self.id)?.cursor.char_range()
    }

    /// Sets the selection or caret in Unicode scalar positions for the next draw.
    pub fn select(self, context: &Context, range: CCursorRange) {
        let mut state = TextEditState::load(context, self.id).unwrap_or_default();
        state.cursor.set_char_range(Some(range));
        state.store(context, self.id);
        context.request_repaint();
    }
}
