//! Modal previews and scrollable decisions with focus restoration.

mod decision;
mod sheet;

pub use decision::{Choice, Outcome, decide};
pub use sheet::preview;
