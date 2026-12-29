/// An editable common palette or control override.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ThemeRole {
    /// The `canvas` colour.
    Canvas,
    /// The `panel` colour.
    Panel,
    /// The `control` colour.
    Control,
    /// The `selection` colour.
    Selection,
    /// The `text` colour.
    Text,
    /// The `secondary` colour.
    Secondary,
    /// The `border` colour.
    Border,
    /// The `accent` colour.
    Accent,
    /// The `accent-fill` colour.
    AccentFill,
    /// The `on-accent` colour.
    OnAccent,
    /// The `warning` colour.
    Warning,
    /// The `error` colour.
    Error,
    /// The `success` colour.
    Success,
    /// The `link` colour.
    Link,
    /// The `edge` colour.
    Edge,
    /// The `focus-ring` colour.
    FocusRing,
    /// The `focus-inner` colour.
    FocusInner,
    /// The `item-fill` colour.
    ItemFill,
    /// The `item-ink` colour.
    ItemInk,
    /// The `indicator` colour.
    Indicator,
    /// The `raised` colour.
    Raised,
    /// The `hovered` colour.
    Hovered,
    /// The `pressed` colour.
    Pressed,
}

impl ThemeRole {
    /// Returns the key used in a mode table.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Canvas => "canvas",
            Self::Panel => "panel",
            Self::Control => "control",
            Self::Selection => "selection",
            Self::Text => "text",
            Self::Secondary => "secondary",
            Self::Border => "border",
            Self::Accent => "accent",
            Self::AccentFill => "accent-fill",
            Self::OnAccent => "on-accent",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Success => "success",
            Self::Link => "link",
            Self::Edge => "edge",
            Self::FocusRing => "focus-ring",
            Self::FocusInner => "focus-inner",
            Self::ItemFill => "item-fill",
            Self::ItemInk => "item-ink",
            Self::Indicator => "indicator",
            Self::Raised => "raised",
            Self::Hovered => "hovered",
            Self::Pressed => "pressed",
        }
    }
}
