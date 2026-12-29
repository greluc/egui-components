use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::ops::RangeInclusive;

use egui::accesskit::{Action, ActionData, Role};
use egui::{EventFilter, Key, Modifiers, Response, Ui};

/// A finite, increasing interval with a positive increment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub(super) start: f64,
    pub(super) end: f64,
    step: f64,
}

/// The endpoints or step cannot represent a finite range of positions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidScale;

impl Display for InvalidScale {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Use finite increasing bounds and a positive representable step")
    }
}

impl Error for InvalidScale {}

impl Scale {
    /// Sets the limits and keyboard increment in the host's numeric unit.
    ///
    /// # Errors
    /// Returns an error for an empty, non-finite or numerically unusable scale.
    pub fn try_new(range: RangeInclusive<f64>, step: f64) -> Result<Self, InvalidScale> {
        let (start, end) = range.into_inner();
        let width = end - start;
        if !(width.is_finite()
            && step.is_finite()
            && step > 0.0
            && step <= width
            && (width / step).is_finite()
            && start + step > start
            && end - step < end)
        {
            return Err(InvalidScale);
        }
        Ok(Self { start, end, step })
    }

    pub(super) fn jump(self, role: Role) -> f64 {
        if role == Role::Slider {
            ((self.end - self.start) / 10.0).max(self.step)
        } else {
            (10.0 * self.step).min(self.end - self.start)
        }
    }

    pub(super) const fn bound(self, value: f64) -> f64 {
        if value.is_nan() {
            self.start
        } else {
            value.clamp(self.start, self.end)
        }
    }

    pub(super) fn fraction(self, value: f64) -> f32 {
        use egui::emath::Numeric;

        f32::from_f64((self.bound(value) - self.start) / (self.end - self.start))
    }

    pub(super) fn at(self, fraction: f32) -> f64 {
        let range = self.end - self.start;
        if fraction >= 1.0 {
            self.end
        } else {
            let steps = (f64::from(fraction) * range / self.step).round();
            self.bound(steps.mul_add(self.step, self.start))
        }
    }

    pub(super) fn expose(self, ui: &Ui, response: &Response, role: Role, value: f64, text: &str) {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(role);
            node.set_min_numeric_value(self.start);
            node.set_max_numeric_value(self.end);
            node.set_numeric_value_step(self.step);
            node.set_numeric_value_jump(self.jump(role));
            node.set_numeric_value(value);
            node.set_value(text);
            if response.enabled() {
                node.add_action(Action::SetValue);
                if value < self.end {
                    node.add_action(Action::Increment);
                }
                if value > self.start {
                    node.add_action(Action::Decrement);
                }
            }
        });
    }

    pub(super) fn adjustment(
        self,
        ui: &Ui,
        response: &Response,
        role: Role,
        value: impl FnOnce() -> f64,
    ) -> Option<f64> {
        if !response.enabled() {
            return None;
        }
        let focused = response.has_focus();
        let slider = role == Role::Slider;
        if focused {
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    response.id,
                    EventFilter {
                        vertical_arrows: true,
                        horizontal_arrows: true,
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
            if take(Key::ArrowUp) || (slider && take(Key::ArrowRight)) {
                Some(pending.offset(self.step))
            } else if take(Key::ArrowDown) || (slider && take(Key::ArrowLeft)) {
                Some(pending.offset(-self.step))
            } else if take(Key::PageUp) {
                Some(pending.offset(self.jump(role)))
            } else if take(Key::PageDown) {
                Some(pending.offset(-self.jump(role)))
            } else if slider && take(Key::Home) {
                Some(Adjustment::Set(self.start))
            } else if slider && take(Key::End) {
                Some(Adjustment::Set(self.end))
            } else {
                change
            }
        })?;
        let next = match adjustment {
            Adjustment::Set(number) => number,
            Adjustment::Offset(delta) => value() + delta,
        };
        Some(self.bound(next))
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
