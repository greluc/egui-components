//! Modal previews, decisions and editable forms with focus restoration.

mod decision;
mod form;
mod pass;
mod sheet;

pub use decision::{Choice, Outcome, decide};
pub use form::{FormAnchor, form, form_at};
pub use sheet::preview;

#[derive(Clone, Copy, Default)]
pub(crate) struct FormPass {
    focus_first: bool,
    input: pass::Input,
}
