use std::error::Error;
use std::fmt::{self, Display, Formatter};

use crate::{Palette, Rgb};

const BORDER_MINIMUM: f64 = 3.0;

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

fn check(
    (foreground, ink): (Foreground, Rgb),
    (background, surface): (Surface, Rgb),
    minimum: f64,
) -> Result<(), ContrastError> {
    let actual = ink.contrast(surface);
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
