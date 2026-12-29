//! Host-labelled facts, messages and result surfaces.
mod facts;
mod surface;
mod text;
pub use facts::{Fact, Property, PropertyEvent};
pub use surface::{Phase, ResultState, Summary, SummaryEvent, Surface};
pub use text::{Badge, Bounded, Strip, Tone};
