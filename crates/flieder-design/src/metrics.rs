//! Shared logical sizes for application controls and motion.

/// Radius of a control corner.
pub const CONTROL_RADIUS: u8 = 6;
/// Clear space separating keyboard focus from selection.
pub const FOCUS_GAP: u8 = 1;
/// Width of a keyboard focus indicator.
pub const FOCUS_WIDTH: u8 = 2;
/// Width of a selected row's leading marker.
pub const SELECTION_WIDTH: i8 = 3;
/// Clear space between the marker and the selected fill.
pub const SELECTION_GAP: i8 = 1;
/// Supporting text in a desktop control.
pub const SUPPORT: u8 = 12;
/// Body text and action labels in desktop applications.
pub const BODY: u8 = 14;
/// Section headings in desktop applications.
pub const HEADING: u8 = 20;
/// Duration in milliseconds of a short transition when motion is enabled.
pub const TRANSITION_MS: u16 = 120;
