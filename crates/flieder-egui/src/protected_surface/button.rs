use std::sync::Arc;

use crate::responsive::Workspace;
use egui::{Align, Color32, Galley, Id, Layout, Painter, Response, Ui, Vec2};

use super::strip::{self, Error};
use crate::ControlLayout;

/// One protected target with up to three host-translated captions.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Button<'label> {
    id: Id,
    name: &'label str,
    alternatives: [Option<&'label str>; 2],
    shortcut: Option<&'label str>,
    artwork: Vec2,
}

impl<'label> Button<'label> {
    /// Supplies the stable target identity and full accessible name.
    pub const fn new(id: Id, name: &'label str) -> Self {
        Self {
            id,
            name,
            alternatives: [None, None],
            shortcut: None,
            artwork: Vec2::ZERO,
        }
    }

    /// Adds shorter visible captions in preference order.
    pub const fn alternatives(
        mut self,
        shorter: &'label str,
        shortest: Option<&'label str>,
    ) -> Self {
        self.alternatives = [Some(shorter), shortest];
        self
    }

    /// Describes the independent host shortcut to assistive technology.
    pub const fn shortcut(mut self, text: &'label str) -> Self {
        self.shortcut = Some(text);
        self
    }

    /// Reserves space beside the caption for host artwork, including the gap.
    pub const fn artwork(mut self, size: Vec2) -> Self {
        self.artwork = size;
        self
    }

    fn measure(self, ui: &Ui, layout: &ControlLayout) -> Result<Vec<Caption>, Error> {
        if !self.artwork.is_finite() || self.artwork.x < 0.0 || self.artwork.y < 0.0 {
            return Err(Error::InvalidSize);
        }
        let mut captions = Vec::new();
        let alternatives = self.alternatives.into_iter().flatten();
        for label in std::iter::once(self.name).chain(alternatives) {
            if label.trim().is_empty() {
                return Err(Error::BlankName);
            }
            let text = ui.painter().layout_no_wrap(
                label.to_owned(),
                layout.font.clone(),
                Color32::PLACEHOLDER,
            );
            let size = text.size();
            let content = egui::vec2(size.x + self.artwork.x, size.y.max(self.artwork.y));
            let target = layout
                .minimum
                .max(content + 2.0 * ui.spacing().button_padding);
            captions.push(Caption { text, target });
        }
        Ok(captions)
    }
}

struct Caption {
    text: Arc<Galley>,
    target: Vec2,
}

struct Plan<'captions> {
    layout: Layout,
    height: f32,
    first: &'captions Caption,
    second: &'captions Caption,
}

fn fit<'captions>(
    first: &'captions [Caption],
    second: &'captions [Caption],
    room: Vec2,
    gap: Vec2,
) -> Option<Plan<'captions>> {
    for layout in [
        Layout::left_to_right(Align::Center),
        Layout::top_down(Align::Min),
    ] {
        // Prefer the least shortening needed across both commands.
        for count in 1..=first.len().max(second.len()) {
            for left in first.iter().take(count) {
                for right in second.iter().take(count) {
                    let a = left.target;
                    let b = right.target;
                    let size = if layout.is_horizontal() {
                        egui::vec2(a.x + gap.x + b.x, a.y.max(b.y))
                    } else {
                        egui::vec2(a.x.max(b.x), a.y + gap.y + b.y)
                    };
                    if size.x <= room.x && size.y <= room.y {
                        return Some(Plan {
                            layout,
                            height: size.y,
                            first: left,
                            second: right,
                        });
                    }
                }
            }
        }
    }
    None
}

/// Fits two independent commands on one row or stacks them at the current font size.
/// Paint each measured caption and the optional artwork inside its response rectangle.
///
/// # Errors
/// Rejects colliding IDs, blank captions, invalid sizes and layouts that cannot show both targets.
pub fn pair(
    ui: &mut Ui,
    id: Id,
    buttons: [Button<'_>; 2],
    paint: impl FnMut(&Painter, &Response, Arc<Galley>),
    work: impl FnOnce(&mut Ui),
) -> Result<[Response; 2], Error> {
    render_pair(ui, id, buttons, Workspace::Protected, paint, work)
}

/// Fits two protected targets of at least 48 points and leaves the dock unscrolled.
///
/// # Errors
/// Rejects colliding IDs, blank captions, invalid sizes and layouts that cannot show both targets.
pub fn docked_pair(
    ui: &mut Ui,
    id: Id,
    buttons: [Button<'_>; 2],
    paint: impl FnMut(&Painter, &Response, Arc<Galley>),
    work: impl FnOnce(&mut Ui),
) -> Result<[Response; 2], Error> {
    render_pair(ui, id, buttons, Workspace::Docked, paint, work)
}

fn render_pair(
    ui: &mut Ui,
    id: Id,
    buttons: [Button<'_>; 2],
    workspace: Workspace,
    mut paint: impl FnMut(&Painter, &Response, Arc<Galley>),
    work: impl FnOnce(&mut Ui),
) -> Result<[Response; 2], Error> {
    let [first, second] = buttons;
    if first.id == second.id || first.id == id || second.id == id {
        return Err(Error::DuplicateId);
    }
    let layout = strip::action_layout(ui, workspace);
    let left = first.measure(ui, &layout)?;
    let right = second.measure(ui, &layout)?;
    let mut room = ui
        .available_rect_before_wrap()
        .shrink(strip::margin())
        .size();
    room.y -= layout.minimum.y;
    let plan =
        fit(&left, &right, room, ui.spacing().item_spacing).ok_or(Error::InsufficientSpace)?;
    strip::reserve(
        ui,
        id,
        plan.height,
        plan.layout,
        workspace,
        |strip| {
            let mut draw = |button: Button<'_>, caption: &Caption| {
                strip.button(
                    button.id,
                    caption.target,
                    button.name,
                    button.shortcut,
                    |painter, response| {
                        paint(painter, response, Arc::clone(&caption.text));
                    },
                )
            };
            Ok([draw(first, plan.first)?, draw(second, plan.second)?])
        },
        work,
    )
}
