//! Named controls and local contrast for host-drawn symbols.

use egui::{Color32, Id, Painter, Rect, Response, Ui};
use flieder_design::SymbolInk;

use crate::{Action, appearance};

/// Reserves a full toolbar target for a symbol drawn by the caller.
/// Paint inside the returned rectangle and supply a localised accessible name.
///
/// # Errors
/// Rejects an empty or whitespace-only name.
pub fn button(ui: &mut Ui, id: Id, name: &str) -> Result<Response, String> {
    if name.trim().is_empty() {
        return Err("A symbol button needs a localised name".into());
    }
    let response = ui.add(Action::toolbar(id, "").accessible_name(name));
    Ok(response.on_hover_text(name))
}

/// Clips host artwork and any required contrast backing to its visual bounds.
/// Resolve the ink against the actual surface beneath the symbol for this state.
pub fn paint(
    painter: &Painter,
    bounds: Rect,
    ink: SymbolInk,
    draw: impl FnOnce(&Painter, Color32),
) {
    let local = painter.with_clip_rect(bounds);
    if let Some(fill) = ink.backing() {
        local.rect_filled(bounds, 0, appearance::colour(fill));
    }
    draw(&local, appearance::colour(ink.ink()));
}

/// Common line symbols drawn with the current interaction foreground.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Glyph {
    /// Close or clear.
    Close,
    /// Closed disclosure.
    Expand,
    /// Open disclosure.
    Collapse,
    /// Smallest value first.
    Ascending,
    /// Largest value first.
    Descending,
    /// A condition requiring attention.
    Warning,
    /// Find text.
    Search,
}
impl Glyph {
    /// Draws a named action whose hit area follows the toolbar density.
    ///
    /// # Errors
    /// Rejects an empty accessible name.
    pub fn show(self, ui: &mut Ui, id: Id, name: &str) -> Result<Response, String> {
        let response = button(ui, id, name)?;
        let painter = ui.painter().with_clip_rect(response.rect);
        let stroke = ui.style().interact(&response).fg_stroke;
        let r = ui.spacing().icon_width.min(response.rect.size().min_elem()) * 0.4;
        let at = |x, y| response.rect.center() + egui::vec2(x, y) * r;
        let line = |a, b| {
            painter.line_segment([a, b], stroke);
        };
        match self {
            Self::Close => {
                line(at(-1.0, -1.0), at(1.0, 1.0));
                line(at(1.0, -1.0), at(-1.0, 1.0));
            }
            Self::Search => {
                painter.circle_stroke(at(-0.25, -0.25), r * 0.7, stroke);
                line(at(0.25, 0.25), at(1.0, 1.0));
            }
            Self::Warning => {
                line(at(-1.0, 1.0), at(1.0, 1.0));
                line(at(1.0, 1.0), at(0.0, -1.0));
                line(at(0.0, -1.0), at(-1.0, 1.0));
                line(at(0.0, -0.3), at(0.0, 0.3));
                painter.circle_filled(at(0.0, 0.65), stroke.width, stroke.color);
            }
            Self::Expand | Self::Collapse | Self::Ascending | Self::Descending => {
                let direction = if self == Self::Expand {
                    egui::Vec2::RIGHT
                } else if self == Self::Ascending {
                    egui::Vec2::UP
                } else {
                    egui::Vec2::DOWN
                };
                let tip = response.rect.center() + direction * r * 0.5;
                for side in [-1.0, 1.0] {
                    line(tip, tip - direction * r + direction.rot90() * side * r);
                }
            }
        }
        Ok(response)
    }
}
