//! Renderer-independent design roles, contrast and language keys.

mod action_metrics;
mod brand;
mod contrast;
mod control_colours;
mod control_size;
mod density_preference;
pub mod document;
mod error_marker;
mod extension_id;
mod input;
mod message;
pub mod metrics;
mod mode;
mod palette;
mod profile;
mod rgb;
mod surfaces;
mod symbol_ink;
mod theme;
#[cfg(feature = "theme-file")]
pub mod theme_document;
#[cfg(feature = "theme-file")]
mod theme_file;
#[cfg(feature = "theme-file")]
mod theme_file_error;
mod viewport;
mod workspace_colours;

pub use action_metrics::ActionMetrics;
pub use contrast::{ContrastError, Foreground, Surface};
pub use control_colours::{ControlColours, ControlSurfaces, Focus, Selection};
pub use control_size::{ControlRole, ControlSize};
pub use density_preference::DensityPreference;
pub use error_marker::ErrorMarker;
pub use extension_id::{ExtensionId, InvalidExtensionId};
pub use input::{Capabilities, Input};
pub use message::Message;
pub use mode::{Mode, Preference, SystemMode};
pub use palette::Palette;
pub use profile::{Density, Profile};
pub use rgb::Rgb;
pub use surfaces::Surfaces;
pub use symbol_ink::SymbolInk;
pub use theme::Theme;
#[cfg(feature = "theme-file")]
pub use theme_document::{
    ThemeDocument, ThemeDocumentError, ThemeExtension, ThemeRegistry, ThemeRole,
};
#[cfg(feature = "theme-file")]
pub use theme_file::ThemeFile;
#[cfg(feature = "theme-file")]
pub use theme_file_error::ThemeFileError;
pub use viewport::Viewport;
pub use workspace_colours::WorkspaceColours;
