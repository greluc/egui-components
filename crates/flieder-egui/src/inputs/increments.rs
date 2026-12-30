use egui::accesskit::{Action, ActionData, Orientation, Role};
use egui::{EventFilter, Key, Modifiers, Response, Ui};

pub(super) fn unbounded_adjustment(
    ui: &Ui,
    response: &Response,
    step: f64,
    value: impl FnOnce() -> Option<f64>,
) -> Option<f64> {
    Increments::unbounded(step)
        .adjust(ui, response, value, None)
        .filter(|n| n.is_finite())
}

pub(super) fn expose_unbounded(ui: &Ui, response: &Response, step: f64, value: Option<f64>) {
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::SpinButton);
        node.set_numeric_value_step(step);
        node.set_numeric_value_jump(Increments::unbounded(step).page);
        if let Some(value) = value {
            node.set_numeric_value(value);
            if response.enabled() {
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
                node.add_action(Action::SetValue);
            }
        }
    });
}

pub(super) struct Increments {
    pub(super) step: f64,
    pub(super) page: f64,
    pub(super) limits: Option<(f64, f64)>,
}

impl Increments {
    const fn unbounded(step: f64) -> Self {
        Self {
            step,
            page: (step * 10.0).min(f64::MAX),
            limits: None,
        }
    }

    pub(super) fn adjust(
        &self,
        ui: &Ui,
        response: &Response,
        value: impl FnOnce() -> Option<f64>,
        position_axis: Option<Orientation>,
    ) -> Option<f64> {
        if !response.enabled() {
            return None;
        }
        let focused = response.has_focus();
        let (increase, decrease) = if position_axis == Some(Orientation::Vertical) {
            (Key::ArrowDown, Key::ArrowUp)
        } else {
            (Key::ArrowUp, Key::ArrowDown)
        };
        let slider = self.limits.is_some();
        if focused {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    response.id,
                    EventFilter {
                        vertical_arrows: true,
                        horizontal_arrows: true,
                        escape: position_axis.is_some(),
                        ..EventFilter::default()
                    },
                );
            });
        }
        let adjustment = ui.input_mut(|input| {
            let mut change = None;
            input.consume_accesskit_action_requests(response.id, |request| {
                let pending = change.unwrap_or(Adjustment::Offset(0.0));
                if request.action == Action::Increment {
                    change = Some(pending.offset(self.step));
                } else if request.action == Action::Decrement {
                    change = Some(pending.offset(-self.step));
                } else if request.action == Action::SetValue
                    && let Some(ActionData::NumericValue(value)) = request.data
                    && value.is_finite()
                {
                    change = Some(Adjustment::Set(value));
                } else {
                    return false;
                }
                true
            });
            if !focused {
                return change;
            }
            let mut take = |key| input.consume_key(Modifiers::NONE, key);
            let pending = change.unwrap_or(Adjustment::Offset(0.0));
            if take(increase) || (slider && take(Key::ArrowRight)) {
                Some(pending.offset(self.step))
            } else if take(decrease) || (slider && take(Key::ArrowLeft)) {
                Some(pending.offset(-self.step))
            } else if take(Key::PageUp) {
                Some(pending.offset(self.page))
            } else if take(Key::PageDown) {
                Some(pending.offset(-self.page))
            } else if let Some((start, _)) = self.limits
                && take(Key::Home)
            {
                Some(Adjustment::Set(start))
            } else if let Some((_, end)) = self.limits
                && take(Key::End)
            {
                Some(Adjustment::Set(end))
            } else {
                change
            }
        })?;
        let next = match adjustment {
            Adjustment::Set(number) => number,
            Adjustment::Offset(delta) => value()? + delta,
        };
        Some(next)
    }
}

#[derive(Clone, Copy)]
enum Adjustment {
    Set(f64),
    Offset(f64),
}

impl Adjustment {
    const fn offset(self, amount: f64) -> Self {
        match self {
            Self::Set(value) => Self::Set(value + amount),
            Self::Offset(delta) => Self::Offset(delta + amount),
        }
    }
}
