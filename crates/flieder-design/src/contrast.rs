use std::error::Error;
use std::fmt::{self, Display, Formatter};

use crate::metrics::BORDER_MINIMUM;
use crate::{ControlColours, Focus, Palette, Rgb};

/// Foreground role of a contrast pair.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Foreground {
    /// Primary label or value.
    Text,
    /// Explanatory label.
    Secondary,
    /// Link or focus indicator.
    Accent,
    /// Warning message.
    Warning,
    /// Error message.
    Error,
    /// Success message.
    Success,
    /// Control boundary or separator.
    Border,
    /// Label on a primary action.
    OnAccent,
    /// Label or symbol on a selected item.
    OnItem,
    /// Hyperlink text.
    Link,
    /// Primary control outline.
    Edge,
    /// Leading selection mark.
    Indicator,
    /// Outer focus ring on the surroundings or a visible stroke on the control.
    Focus,
}

/// Background role of a contrast pair.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Surface {
    /// Workspace.
    Canvas,
    /// Window or notice.
    Panel,
    /// Resting control.
    Control,
    /// Selected row or toggle.
    Selection,
    /// Primary action.
    AccentFill,
    /// Selected item with independent foreground and background colours.
    Item,
    /// Raised control background.
    Raised,
    /// Control beneath the pointer.
    Hovered,
    /// Pressed or open control.
    Pressed,
}

/// An opaque colour pair below its required contrast.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ContrastError {
    /// Failing foreground role.
    pub foreground: Foreground,
    /// Surface behind the foreground.
    pub background: Surface,
    /// Unrounded WCAG contrast ratio.
    pub actual: f64,
    /// Inclusive minimum for the role and mode.
    pub minimum: f64,
}

impl Display for ContrastError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} on {:?} has contrast {}:1, below {}:1",
            self.foreground, self.background, self.actual, self.minimum
        )
    }
}

impl Error for ContrastError {}

impl Palette {
    /// Checks the opaque foreground and surface pairs after role overrides.
    ///
    /// # Errors
    ///
    /// Returns the first pair below its unrounded minimum.
    ///
    /// # Examples
    ///
    /// ```
    /// use flieder_design::{Mode, Palette, Rgb};
    ///
    /// let mut palette = Palette::new(Mode::Dark, Rgb::SKY);
    /// palette.canvas = Rgb::new(0x12, 0x20, 0x2d);
    /// palette.validate()?;
    /// # Ok::<(), flieder_design::ContrastError>(())
    /// ```
    pub fn validate(&self) -> Result<(), ContrastError> {
        let minimum = self.mode.text_minimum();
        for background in [
            (Surface::Canvas, self.canvas),
            (Surface::Panel, self.panel),
            (Surface::Control, self.control),
            (Surface::Selection, self.selection),
        ] {
            for foreground in [
                (Foreground::Text, self.text),
                (Foreground::Secondary, self.secondary),
                (Foreground::Accent, self.accent),
                (Foreground::Warning, self.warning),
                (Foreground::Error, self.error),
                (Foreground::Success, self.success),
            ] {
                check(foreground, background, minimum)?;
            }
            check(
                (Foreground::Border, self.border),
                background,
                BORDER_MINIMUM,
            )?;
        }
        check(
            (Foreground::OnAccent, self.on_accent),
            (Surface::AccentFill, self.accent_fill),
            minimum,
        )
    }
}

impl ControlColours {
    /// Checks the common palette, control colours and both tones of the focus outline.
    ///
    /// # Errors
    ///
    /// Returns the first pair below its unrounded minimum.
    pub fn validate(&self, palette: &Palette) -> Result<(), ContrastError> {
        palette.validate()?;
        for surface in [
            (Surface::Canvas, palette.canvas),
            (Surface::Panel, palette.panel),
            (Surface::Control, palette.control),
        ] {
            check(
                (Foreground::Link, self.link),
                surface,
                palette.mode.text_minimum(),
            )?;
            check((Foreground::Edge, self.edge), surface, BORDER_MINIMUM)?;
            check(
                (Foreground::Indicator, self.selection.indicator),
                surface,
                BORDER_MINIMUM,
            )?;
            check(
                (Foreground::Focus, self.focus.ring),
                surface,
                BORDER_MINIMUM,
            )?;
        }
        self.focus
            .check((Surface::AccentFill, palette.accent_fill))?;
        self.focus.check((Surface::Item, self.selection.fill))?;
        if let Some(states) = self.surfaces {
            let raised = (Surface::Raised, states.raised);
            check((Foreground::Border, palette.border), raised, BORDER_MINIMUM)?;
            for surface in [
                raised,
                (Surface::Hovered, states.hovered),
                (Surface::Pressed, states.pressed),
            ] {
                for ink in [
                    (Foreground::Text, palette.text),
                    (Foreground::Secondary, palette.secondary),
                ] {
                    check(ink, surface, palette.mode.text_minimum())?;
                }
                self.focus.check(surface)?;
            }
        }
        check(
            (Foreground::OnItem, self.selection.ink),
            (Surface::Item, self.selection.fill),
            palette.mode.text_minimum(),
        )
    }
}

impl Focus {
    fn check(self, surface: (Surface, Rgb)) -> Result<(), ContrastError> {
        let actual = self
            .ring
            .contrast(surface.1)
            .max(self.inner.contrast(surface.1));
        require(Foreground::Focus, surface.0, actual, BORDER_MINIMUM)
    }
}

fn check(
    (foreground, ink): (Foreground, Rgb),
    (background, surface): (Surface, Rgb),
    minimum: f64,
) -> Result<(), ContrastError> {
    require(foreground, background, ink.contrast(surface), minimum)
}

fn require(
    foreground: Foreground,
    background: Surface,
    actual: f64,
    minimum: f64,
) -> Result<(), ContrastError> {
    if actual < minimum {
        return Err(ContrastError {
            foreground,
            background,
            actual,
            minimum,
        });
    }
    Ok(())
}
