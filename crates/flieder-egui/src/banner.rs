//! A persistent state, host artwork and a separately operable command.

use egui::accesskit::Role;
use egui::{Align, Id, Layout, Painter, Rect, Response, Sense, Ui, Vec2, WidgetInfo};
use flieder_design::ControlRole;

use crate::{Action, ControlLayout};

const SYMBOL: f32 = 24.0;

/// A full localised name and a shorter translation with optional explicit line breaks.
#[derive(Clone, Copy, Debug)]
pub struct Caption<'a> {
    name: &'a str,
    short: &'a str,
}

impl<'a> Caption<'a> {
    /// Supplies both translations, preserving the full name for assistive technology.
    #[must_use]
    pub const fn new(name: &'a str, short: &'a str) -> Self {
        Self { name, short }
    }
}

/// Shows a status and command at the current text size, stacking when short captions cannot fit.
/// Give each distinct command its own ID, including a replacement after an immediate press.
pub fn show(
    ui: &mut Ui,
    id: Id,
    state: Caption<'_>,
    command: Caption<'_>,
    draw: impl FnOnce(&Painter, Rect),
) -> Response {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let width = ui.available_width();
    let spacing = ui.spacing();
    let gap = spacing.item_spacing.x;
    let offset = SYMBOL + gap;
    let padding = spacing.button_padding * 2.0;
    let ink = ui.visuals().text_color();
    let measure = |text: &str, wrap| {
        ui.painter()
            .layout(text.to_owned(), layout.font.clone(), ink, wrap)
    };
    let target = |label: &str| {
        layout
            .minimum
            .max(measure(label, f32::INFINITY).size() + padding)
    };
    let full = target(command.name);
    let status = measure(state.name, f32::INFINITY);
    let (label, verb, button) = if offset + status.size().x + gap + full.x <= width {
        (status, command.name, full)
    } else {
        let short = measure(state.short, (width - offset).max(1.0));
        (short, command.short, target(command.short))
    };
    let size = egui::vec2(offset + label.size().x, SYMBOL.max(label.size().y));
    let (direction, height) = if size.x + gap + button.x <= width {
        (Layout::left_to_right(Align::Center), size.y.max(button.y))
    } else {
        (
            Layout::top_down(Align::Min),
            size.y + spacing.item_spacing.y + button.y,
        )
    };
    ui.allocate_ui_with_layout(egui::vec2(width, height), direction, |ui| {
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let mark = Rect::from_center_size(
            egui::pos2(SYMBOL.mul_add(0.5, rect.left()), rect.center().y),
            Vec2::splat(SYMBOL),
        );
        draw(&ui.painter().with_clip_rect(mark), mark);
        let pos = egui::pos2(
            rect.left() + offset,
            label.size().y.mul_add(-0.5, rect.center().y),
        );
        ui.painter().galley(pos, label, ink);
        response.widget_info(|| WidgetInfo::labeled(Role::Status, ui.is_enabled(), state.name));
        ui.add(Action::new(id, verb).accessible_name(command.name))
    })
    .inner
}
