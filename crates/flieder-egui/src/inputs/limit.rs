use std::any::TypeId;
use std::ops::Range;

use egui::text::CharIndex;
use egui::{Response, TextBuffer};

/// Applies a scalar limit after selection deletion, before each insertion.
pub(super) fn draw(
    draft: &mut dyn TextBuffer,
    limit: Option<usize>,
    editor: impl FnOnce(&mut dyn TextBuffer) -> Response,
) -> Insertion {
    let Some(limit) = limit else {
        return Insertion {
            response: editor(draft),
            rejected: false,
        };
    };
    let mut buffer = Limited {
        draft,
        limit,
        rejected: false,
    };
    Insertion {
        response: editor(&mut buffer),
        rejected: buffer.rejected,
    }
}

pub(super) struct Insertion {
    pub(super) response: Response,
    pub(super) rejected: bool,
}

struct Limited<'draft> {
    draft: &'draft mut dyn TextBuffer,
    limit: usize,
    rejected: bool,
}

impl TextBuffer for Limited<'_> {
    fn is_mutable(&self) -> bool {
        self.draft.is_mutable()
    }

    fn as_str(&self) -> &str {
        self.draft.as_str()
    }

    fn insert_text(&mut self, text: &str, position: CharIndex) -> usize {
        let room = self.limit.saturating_sub(self.as_str().chars().count());
        let insert = if let Some((end, _)) = text.char_indices().nth(room) {
            self.rejected = true;
            text.split_at(end).0
        } else {
            text
        };
        self.draft.insert_text(insert, position)
    }

    fn delete_char_range(&mut self, range: Range<CharIndex>) {
        self.draft.delete_char_range(range);
    }

    fn type_id(&self) -> TypeId {
        TypeId::of::<Limited<'static>>()
    }
}
