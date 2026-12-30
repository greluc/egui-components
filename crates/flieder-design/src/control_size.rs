use crate::Density;

/// Single-line controls with shared sizing rules.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ControlRole {
    /// Main command or toggle.
    Action,
    /// Command in a toolbar or a table row.
    Toolbar,
    /// Main navigation with a leading icon.
    WorkspaceTab,
    /// Local tab attached to a panel.
    PanelTab,
    /// Segment with a label and optional count.
    TextSegment,
    /// Square segment with a short number.
    NumericSegment,
    /// Single-line search field.
    Search,
    /// Row with a selectable surface or embedded controls.
    TableRow,
}

/// Starting dimensions in logical points before measuring content.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ControlSize {
    /// Visible single-line height.
    pub visual: f32,
    /// Minimum height reserved for layout and interaction.
    pub target: f32,
    /// Control label font size.
    pub label: f32,
    /// Clearance between independent controls.
    pub gap: f32,
}

impl Density {
    /// Returns role dimensions at normal text size.
    #[must_use]
    pub const fn size(self, role: ControlRole) -> ControlSize {
        let (action, tool, workspace, panel, label) = match self {
            Self::Compact => (32.0, 28.0, 26.0, 24.0, 13.0),
            Self::Comfortable => (36.0, 32.0, 32.0, 28.0, 14.0),
            Self::Touch => (48.0, 48.0, 36.0, 32.0, 16.0),
        };
        let visual: f32 = match role {
            ControlRole::Action | ControlRole::Search => action,
            ControlRole::WorkspaceTab => workspace,
            ControlRole::PanelTab => panel,
            ControlRole::Toolbar
            | ControlRole::TextSegment
            | ControlRole::NumericSegment
            | ControlRole::TableRow => tool,
        };
        ControlSize {
            visual,
            target: visual.max(self.target()),
            label,
            gap: self.gap(),
        }
    }
}
