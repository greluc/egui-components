//! Localised input controls with stable identities and accessible values.

mod capture;
mod change;
mod choices;
mod combo;
mod edit;
mod gesture;
mod number;
mod option;
mod pages;
mod position;
mod position_axis;
mod position_preview;
mod preview;
mod roving;
mod scale;
mod setting;
mod shortcut;
mod slider;

pub use capture::{CapturedKey, EscapeKey, KeyOverlap};
pub use change::Change;
pub use choices::{Bridge, Choice, Choices};
pub use combo::ComboResponse;
pub use edit::{Edit, EditEvent, EditResponse};
pub use number::{Number, NumberError, NumberEvent};
pub use position::Position;
pub use position_preview::PositionPreview;
pub use preview::preview;
pub use scale::{InvalidScale, Scale};
pub use setting::{Setting, check};
pub use shortcut::{ShortcutEvent, ShortcutField};
pub use slider::Slider;
