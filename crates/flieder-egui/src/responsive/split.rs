use crate::ViewTheme;
use egui::{
    CursorIcon, Id, Key, Modifiers, Rect, Response, Sense, Ui, UiBuilder,
    accesskit::{Action, Role},
};

/// Direction in which the first pane grows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Left and right panes.
    Horizontal,
    /// Upper and lower panes.
    Vertical,
}

/// A single resizable boundary without child frames.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Split<'a> {
    id: Id,
    name: &'a str,
    axis: Axis,
    minima: [f32; 2],
    target: Option<f32>,
}
/// Layout of the split and the requested share of the first pane.
pub struct Panes<R> {
    /// First child bounds.
    pub first: Rect,
    /// Second child bounds.
    pub second: Rect,
    /// Separator with its own exclusive hit area.
    pub handle: Response,
    /// Fraction of usable span assigned to the first pane.
    pub share: f32,
    /// Result from the nested content.
    pub inner: R,
}
impl<'a> Split<'a> {
    /// Uses half a standard control target for the divider.
    pub const fn new(id: Id, name: &'a str, axis: Axis) -> Self {
        Self {
            id,
            name,
            axis,
            minima: [0.0; 2],
            target: None,
        }
    }
    /// Reserves a drag target in points independently of the visible stroke.
    pub const fn target(mut self, points: f32) -> Self {
        self.target = Some(points);
        self
    }
    /// Shrinks both minimum sizes proportionally when space is insufficient.
    pub const fn minimum(mut self, first: f32, second: f32) -> Self {
        self.minima = [first, second];
        self
    }
    /// Draws both clipped panes and returns the ratio for the host to retain.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        area: Rect,
        share: f32,
        draw: impl FnOnce(&mut Ui, &mut Ui) -> R,
    ) -> Panes<R> {
        let axis = usize::from(self.axis == Axis::Vertical);
        let length = area.size()[axis].max(0.0);
        let width = self
            .target
            .unwrap_or_else(|| ui.spacing().interact_size.y * 0.5)
            .max(1.0)
            .min(length);
        let span = length - width;
        let [a, b] = self.minima.map(|n| n.max(0.0));
        let (min, max) = if a + b > span {
            let joint = span * (a / (a + b));
            (joint, joint)
        } else {
            (a, span - b)
        };
        let offset = (span * share).max(min).min(max);
        let mut handle = area;
        handle.min[axis] += offset;
        handle.max[axis] = handle.min[axis] + width;
        let mut response = ui
            .interact(handle, self.id, Sense::click_and_drag())
            .on_hover_cursor(if axis == 0 {
                CursorIcon::ResizeHorizontal
            } else {
                CursorIcon::ResizeVertical
            });
        if response.clicked() || response.drag_started() {
            response.request_focus();
        }
        let delta = self.adjust(ui, &response, axis);
        let next = (offset + delta).clamp(min, max);
        let share = if span > 0.0 { next / span } else { share };
        handle.min[axis] = area.min[axis] + next;
        handle.max[axis] = handle.min[axis] + width;
        response.rect = handle;
        let mut first = area;
        let mut second = area;
        first.max[axis] = handle.min[axis];
        second.min[axis] = handle.max[axis];
        let pane = |ui: &mut Ui, key, rect| {
            let mut child =
                ui.new_child(UiBuilder::new().scope_id(self.id.with(key)).max_rect(rect));
            child.shrink_clip_rect(rect);
            child
        };
        let inner = draw(&mut pane(ui, false, first), &mut pane(ui, true, second));
        self.paint(ui, &response, share);
        ui.advance_cursor_after_rect(area);
        Panes {
            first,
            second,
            handle: response,
            share,
            inner,
        }
    }
    fn adjust(self, ui: &Ui, response: &Response, axis: usize) -> f32 {
        if !response.enabled() {
            return 0.0;
        }
        let (less, more) = match self.axis {
            Axis::Horizontal => (Key::ArrowLeft, Key::ArrowRight),
            Axis::Vertical => (Key::ArrowUp, Key::ArrowDown),
        };
        let delta = response.drag_delta()[axis];
        let distance = ui.spacing().interact_size.y * 0.25;
        let focused = response.has_focus();
        ui.input_mut(|input| {
            let mut step = |key, action| {
                f32::from(u8::from(
                    (focused && input.consume_key(Modifiers::NONE, key))
                        || input.has_accesskit_action_request(self.id, action),
                ))
            };
            let steps = step(more, Action::Increment) - step(less, Action::Decrement);
            steps.mul_add(distance, delta)
        })
    }
    fn paint(self, ui: &Ui, response: &Response, share: f32) {
        let rect = response.rect;
        let stroke = ui.style().interact(response).fg_stroke;
        let ends = match self.axis {
            Axis::Horizontal => [rect.center_top(), rect.center_bottom()],
            Axis::Vertical => [rect.left_center(), rect.right_center()],
        };
        ui.painter().line_segment(ends, stroke);
        if response.has_focus() {
            ViewTheme::paint_focus(
                ui,
                response,
                ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
            );
        }
        ui.ctx().accesskit_node_builder(self.id, |node| {
            node.set_role(Role::Splitter);
            node.set_label(self.name);
            node.set_numeric_value(f64::from(share));
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(1.0);
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        });
    }
}
