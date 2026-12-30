//! Shared dimensions, contrast thresholds and timing for application controls.

pub(crate) const BORDER_MINIMUM: f64 = 3.0;

/// Radius of a control corner.
pub const CONTROL_RADIUS: u8 = 2;
/// Horizontal inset for panel commands and diagram captions.
pub const PANEL_INSET: i8 = 12;
/// Clear space separating keyboard focus from selection.
pub const FOCUS_GAP: u8 = 1;
/// Width of a keyboard focus indicator.
pub const FOCUS_WIDTH: u8 = 2;
/// Width of a selected row's leading marker.
pub const SELECTION_WIDTH: i8 = 4;
/// Upper edge of the current workspace.
pub const WORKSPACE_TAB: u8 = 3;
/// Upper edge of a local panel tab.
pub const PANEL_TAB: u8 = 2;
/// Clear space between the marker and the selected fill.
pub const SELECTION_GAP: i8 = 1;
/// Supporting text in a desktop control.
pub const SUPPORT: u8 = 12;
/// Body text and the baseline for scalable desktop control labels.
pub const BODY: u8 = 14;
/// Section headings in desktop applications.
pub const HEADING: u8 = 20;
/// Duration in milliseconds of a short transition when motion is enabled.
pub const TRANSITION_MS: u16 = 120;
