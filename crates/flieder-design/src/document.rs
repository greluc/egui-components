//! Publication geometry in print points (1/72 inch) and millimetres for both page orientations.
//!
//! ```
//! use flieder_design::Mode;
//! use flieder_design::document::{Heading, TABLE};
//!
//! let gap = Heading::H1.spacing().at_page_start();
//! assert_eq!((gap.before, gap.after), (0, 14));
//! let colours = Mode::Light.document_table();
//! assert_eq!(colours.row(0), colours.paper);
//! assert_eq!(TABLE.padding_x, 8);
//! ```

mod heading;
mod sheet_title;
mod table_colours;
mod table_metrics;

pub use heading::{Heading, Spacing};
pub use sheet_title::{SHEET_TITLE, SheetTitle};
pub use table_colours::TableColours;
pub use table_metrics::{TABLE, TableMetrics};
