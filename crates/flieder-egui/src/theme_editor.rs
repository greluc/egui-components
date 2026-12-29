//! Host-owned editing of a personal accent in opaque sRGB.

use egui::{Id, TextEdit, Ui};
use flieder_design::{Message, Rgb, Theme};

use crate::{Action, Field};

/// A pending colour and its last confirmed theme.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Draft {
    saved: Theme,
    pending: Option<Theme>,
    text: String,
}

impl Draft {
    /// Starts editing the original seed of a preset or custom theme.
    #[must_use]
    pub fn new(theme: Theme) -> Self {
        let Rgb { red, green, blue } = theme.accent();
        Self {
            saved: theme,
            pending: Some(theme),
            text: format!("#{red:02X}{green:02X}{blue:02X}"),
        }
    }

    /// Returns the theme to display, falling back to the saved choice during invalid input.
    #[must_use]
    pub fn preview(&self) -> Theme {
        self.pending.unwrap_or(self.saved)
    }

    /// Returns the confirmed choice for the host's settings.
    #[must_use]
    pub const fn saved(&self) -> Theme {
        self.saved
    }
}

impl Default for Draft {
    fn default() -> Self {
        Self::new(Theme::default())
    }
}

/// A confirmed edit command for the host to reconcile after drawing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Edit {
    /// Use the confirmed custom seed.
    Apply,
    /// Discard the draft and restore the saved choice.
    Cancel,
    /// Restore the default supplied by the host.
    Reset,
}

/// Edits an accent in `#RRGGBB` form, with a localised correction and command labels.
/// Store the draft across frames and draw the preview using [`Draft::preview`].
///
/// # Examples
///
/// ```
/// use egui::{Id, Ui};
/// use flieder_egui::design::{Mode, Palette, Theme};
/// use flieder_egui::theme_editor::{self, Draft, Edit};
///
/// fn accent(ui: &mut Ui, draft: &mut Draft, mode: Mode, confirm: impl FnOnce(Theme)) -> Palette {
///     let edit = theme_editor::show(
///         ui,
///         Id::unique("workbench-accent"),
///         draft,
///         Theme::Violet,
///         "Enter a colour in the form #RRGGBB.",
///         |key| key.resolve("en-GB", None),
///     );
///     if matches!(edit, Some(Edit::Apply | Edit::Reset)) {
///         confirm(draft.saved());
///     }
///     Palette::new(mode, draft.preview().accent())
/// }
/// ```
pub fn show<'label>(
    ui: &mut Ui,
    id: Id,
    draft: &mut Draft,
    default: Theme,
    invalid_hex: &str,
    label: impl Fn(Message) -> &'label str,
) -> Option<Edit> {
    let input = TextEdit::singleline(&mut draft.text).desired_width(f32::INFINITY);
    let field = Field::new(id.with("colour"), label(Message::Accent), input)
        .with_error(draft.pending.is_none().then_some(invalid_hex));
    if ui.add(field).changed() {
        draft.pending = parse(&draft.text).map(Theme::Custom);
    }
    let edit = ui
        .horizontal_wrapped(|ui| {
            let mut clicked = None;
            for (command, key) in [
                (Edit::Apply, Message::Apply),
                (Edit::Cancel, Message::Cancel),
                (Edit::Reset, Message::Reset),
            ] {
                let enabled = command != Edit::Apply || draft.pending.is_some();
                let button = Action::new(id.with(key.id()), label(key));
                if ui.add_enabled(enabled, button).clicked() {
                    clicked = Some(command);
                }
            }
            clicked
        })
        .inner?;
    match edit {
        Edit::Apply => draft.saved = draft.preview(),
        Edit::Cancel => *draft = Draft::new(draft.saved),
        Edit::Reset => *draft = Draft::new(default),
    }
    Some(edit)
}

fn parse(text: &str) -> Option<Rgb> {
    const HEX_DIGITS: usize = 6;

    let digits = text.strip_prefix('#')?;
    if digits.len() != HEX_DIGITS || !digits.as_bytes().iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
    Some(Rgb::new(red, green, blue))
}
