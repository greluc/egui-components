use egui::accesskit::{Action, Orientation, Role};
use egui::emath::Numeric;
use egui::{Id, Key, Modifiers, Response, Ui};

use super::{Change, Position, Scale, Slider, gesture};

#[derive(Clone, Copy)]
pub(super) struct AxisEdit {
    pass: u64,
    axis: PositionAxis,
    confirmed: Position,
    value: f32,
}

impl AxisEdit {
    pub(super) fn previous(ui: &Ui, id: Id) -> Option<Self> {
        let pass = ui.ctx().cumulative_pass_nr();
        ui.data(|data| data.get_temp::<Self>(id))
            .filter(|edit| edit.pass == pass || edit.pass + 1 == pass)
    }
}

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub(super) enum PositionAxis {
    Across,
    Down,
}

impl PositionAxis {
    pub(super) fn show(
        self,
        ui: &mut Ui,
        id: Id,
        label: &str,
        position: &mut Position,
        format: &impl Fn(f32) -> String,
        interactive: bool,
    ) -> Option<Change<Position>> {
        let slider = Slider::new(id.with(self), label, Scale::POSITION);
        let response = slider.track(ui);
        let confirmed = match self {
            Self::Across => position.x(),
            Self::Down => position.y(),
        };
        let edit = AxisEdit::previous(ui, id);
        if !interactive || edit.is_some_and(|edit| edit.axis != self) {
            slider.paint(ui, &response, f64::from(confirmed), format(confirmed));
            return None;
        }
        let current = edit.map_or(confirmed, |edit| edit.value);
        let pointer = gesture::draft::<f64>(ui, response.id).is_some();
        let event = if edit.is_some_and(|edit| edit.confirmed != *position) {
            Some(Change::Revert)
        } else if pointer || (edit.is_none() && ui.input(|input| input.pointer.primary_pressed())) {
            slider
                .pointer(ui, &response, f64::from(confirmed))
                .map(|event| event.map(f32::from_f64))
        } else if edit.is_some()
            && (!response.has_focus()
                || !response.enabled()
                || ui.input(|input| input.pointer.primary_pressed()))
        {
            Some(Change::Revert)
        } else {
            self.adjust(ui, &response, confirmed, current, edit.is_some())
        };
        let value = event.map_or(current, |event| event.display(confirmed));
        let held = gesture::captured::<f64>(ui, response.id);
        let typing = !pointer && edit.is_some();
        if matches!(event, Some(Change::Preview(_))) || (event.is_none() && (typing || held)) {
            let edit = AxisEdit {
                pass: ui.ctx().cumulative_pass_nr(),
                axis: self,
                confirmed: *position,
                value,
            };
            ui.data_mut(|data| data.insert_temp(id, edit));
        } else if edit.is_some() {
            ui.data_mut(|data| data.remove::<AxisEdit>(id));
        }
        slider.paint(ui, &response, f64::from(value), format(value));
        let place = |coordinate| match self {
            Self::Across => Position::new(coordinate, position.y()),
            Self::Down => Position::new(position.x(), coordinate),
        };
        let event = event.map(|change| change.map(place));
        *position = place(value);
        event
    }

    fn adjust(
        self,
        ui: &Ui,
        response: &Response,
        confirmed: f32,
        current: f32,
        editing: bool,
    ) -> Option<Change<f32>> {
        if !response.enabled() {
            return None;
        }
        let focused = response.has_focus();
        let accessible = ui.input(|input| {
            [Action::SetValue, Action::Increment, Action::Decrement]
                .into_iter()
                .any(|action| input.has_accesskit_action_request(response.id, action))
        });
        let axis = match self {
            Self::Across => Orientation::Horizontal,
            Self::Down => Orientation::Vertical,
        };
        let scale = Scale::POSITION;
        let next = scale.adjustment_on(
            ui,
            response,
            Role::Slider,
            || f64::from(current),
            Some(axis),
        );
        if focused
            && editing
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            return Some(Change::Revert);
        }
        let value = next.map_or(current, |value| f32::from_f64(scale.snap(value)));
        let changed = value.ne(&current);
        if (accessible && next.is_some())
            || (focused && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter)))
        {
            if value.ne(&confirmed) {
                ui.ctx().request_repaint();
                return Some(Change::Commit { value, changed });
            }
            return editing.then_some(Change::Revert);
        }
        changed.then_some(Change::Preview(value))
    }
}
