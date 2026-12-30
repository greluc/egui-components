//! Virtual text, aligned comparisons and variable-height reports.
mod column;
mod layout_key;
mod lines;
mod report;

pub use column::Column;
pub use layout_key::LayoutKey;
pub use lines::{Line, Lines, Mark};
pub use report::Report;
