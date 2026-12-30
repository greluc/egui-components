use egui::accesskit::{Action, Role};
use egui::{Event, EventFilter, Id, Key, Response, ScrollArea, Sense, TextStyle, Ui, UiBuilder};

use crate::ViewTheme;

/// The horizontal extent of one visible lane, measured in logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Column {
    /// Stable keyboard focus target independent of row and translation.
    pub id: Id,
    /// Clamped distance from the left edge.
    pub offset: f32,
    /// Width of the inner viewport.
    pub viewport_width: f32,
    /// Width of the currently built rows, including their gutters.
    pub content_width: f32,
}

impl Column {
    /// Last reachable position, or zero when all visible rows fit.
    #[must_use]
    pub const fn limit(self) -> f32 {
        (self.content_width - self.viewport_width).max(0.0)
    }

    fn destination(self, ui: &Ui, focused: bool) -> Option<f32> {
        let limit = self.limit();
        let step = ui.text_style_height(&TextStyle::Monospace);
        let mut x = self.offset;
        ui.input_mut(|input| {
            if input.has_accesskit_action_request(self.id, Action::ScrollLeft) {
                x = (x - self.viewport_width).max(0.0);
            }
            if input.has_accesskit_action_request(self.id, Action::ScrollRight) {
                x = (x + self.viewport_width).min(limit);
            }
            if !focused {
                return;
            }
            input.events.retain(|event| {
                let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                else {
                    return true;
                };
                if !modifiers.is_none() {
                    return true;
                }
                let next = if *key == Key::ArrowLeft {
                    (x - step).max(0.0)
                } else if *key == Key::ArrowRight {
                    (x + step).min(limit)
                } else if *key == Key::Home {
                    0.0
                } else if *key == Key::End {
                    limit
                } else {
                    return true;
                };
                let unchanged = (x - next).abs() <= f32::EPSILON;
                x = next;
                unchanged
            });
        });
        ((self.offset - x).abs() > f32::EPSILON).then_some(x)
    }

    fn publish(self, ui: &Ui, response: &Response) {
        ui.data_mut(|data| data.insert_temp(self.id, self));
        ui.ctx().accesskit_node_builder(self.id, |node| {
            if response.rect.is_positive() {
                node.set_bounds(crate::accesskit_bounds(response.rect));
            }
            node.set_scroll_x(self.offset.into());
            node.set_scroll_x_min(0.0);
            node.set_scroll_x_max(self.limit().into());
            if response.enabled() && self.offset > 0.0 {
                node.add_action(Action::ScrollLeft);
            }
            if response.enabled() && self.offset < self.limit() {
                node.add_action(Action::ScrollRight);
            }
        });
    }
}

pub(super) fn show(
    ui: &mut Ui,
    id: Id,
    name: Option<&str>,
    requested: Option<f32>,
    rows: impl FnOnce(&mut Ui),
) {
    let mut group = UiBuilder::new()
        .scope_id(id)
        .accessibility_role(Role::ScrollView)
        .sense(Sense::focusable_noninteractive());
    if let Some(name) = name {
        group = group.accessibility_label(name);
    }
    let previous = ui.data(|data| data.get_temp::<Column>(id));
    let pending = ui.data_mut(|data| data.remove_temp::<f32>(id));
    let target = requested
        .zip(previous)
        .map(|(x, column)| x.min(column.limit()))
        .or(pending);
    let result = ui.scope_builder(group, |ui| {
        let mut area = ScrollArea::horizontal().auto_shrink([false, true]);
        if let Some(x) = target {
            area = area.horizontal_scroll_offset(x);
        }
        area.show(ui, rows)
    });
    let mut response = result.response;
    response.rect = response.rect.intersect(ui.clip_rect());
    if response.enabled()
        && response.contains_pointer()
        && ui.input(|input| input.pointer.primary_pressed())
    {
        response.request_focus();
    }
    let area = result.inner;
    let column = Column {
        id,
        offset: area.state.clamped_offset().x,
        viewport_width: area.inner_rect.width(),
        content_width: area.content_size.x,
    };
    if response.has_focus() {
        ui.memory_mut(|memory| {
            memory.set_focus_lock_filter(
                id,
                EventFilter {
                    horizontal_arrows: column.limit() > 0.0,
                    ..EventFilter::default()
                },
            );
        });
    }
    // Resolve keystrokes against this frame's rows so a resize or data change can release an edge key.
    let destination = requested.map(|x| x.min(column.limit())).or_else(|| {
        if response.enabled() {
            column.destination(ui, response.has_focus())
        } else {
            None
        }
    });
    if let Some(x) = destination.filter(|x| (*x - column.offset).abs() > f32::EPSILON) {
        ui.data_mut(|data| data.insert_temp(id, x));
        ui.request_repaint();
    } else if let Some(x) = target.or_else(|| previous.map(|column| column.offset))
        && (x - column.offset).abs() > f32::EPSILON
    {
        ui.request_repaint();
    }
    column.publish(ui, &response);
    ViewTheme::focus_inside(ui, &response);
}
