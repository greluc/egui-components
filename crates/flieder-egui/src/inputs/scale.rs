use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::ops::RangeInclusive;

use egui::accesskit::{Action, Orientation, Role};
use egui::{Response, Ui};

use super::increments::Increments;

#[derive(Clone, Copy, Debug, PartialEq)]
enum SliderPages {
    Tenths,
    WholeSteps,
    Explicit { drag: f64, page: f64 },
}

/// A finite, increasing interval with a positive increment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub(super) start: f64,
    pub(super) end: f64,
    step: f64,
    slider_pages: SliderPages,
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
    pub(crate) const UNIT: Self = Self {
        start: 0.0,
        end: 1.0,
        step: 0.01,
        slider_pages: SliderPages::Tenths,
    };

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
        Ok(Self {
            start,
            end,
            step,
            slider_pages: SliderPages::Tenths,
        })
    }

    /// Sets the pointer grid, arrow increment and page jump in the same host unit.
    /// The two keyboard distances may exceed a short interval and clamp at its ends.
    ///
    /// # Errors
    /// Returns an error for an invalid pointer grid or a non-positive, non-finite
    /// or numerically unusable keyboard distance.
    pub fn try_with_steps(
        range: RangeInclusive<f64>,
        drag: f64,
        step: f64,
        page: f64,
    ) -> Result<Self, InvalidScale> {
        let scale = Self::try_new(range, drag)?;
        for distance in [step, page] {
            if !distance.is_finite()
                || distance <= 0.0
                || scale.start + distance <= scale.start
                || scale.end - distance >= scale.end
            {
                return Err(InvalidScale);
            }
        }
        Ok(Self {
            step,
            slider_pages: SliderPages::Explicit { drag, page },
            ..scale
        })
    }

    /// Rounds an automatic page jump to the nearest whole number of steps, at least one.
    /// Explicit distances from [`Self::try_with_steps`] take precedence.
    /// Track clicks, page keys and the accessibility tree use the same jump.
    ///
    /// ```
    /// use egui::{Id, Ui};
    /// use flieder_egui::inputs::{InvalidScale, Scale, Slider};
    ///
    /// fn length(ui: &mut Ui, current: f64) -> Result<Option<f64>, InvalidScale> {
    ///     let scale = Scale::try_new(0.0..=126.0, 1.0)?.with_step_aligned_pages();
    ///     let slider = Slider::new(Id::unique("length"), "Length", scale);
    ///     Ok(slider.show(ui, current, |value| format!("{value} mm")))
    /// }
    /// ```
    #[must_use]
    pub const fn with_step_aligned_pages(mut self) -> Self {
        if matches!(self.slider_pages, SliderPages::Tenths) {
            self.slider_pages = SliderPages::WholeSteps;
        }
        self
    }

    pub(super) fn jump(self, role: Role) -> f64 {
        if role == Role::Slider {
            let tenth = (self.end - self.start) / 10.0;
            match self.slider_pages {
                SliderPages::Explicit { page, .. } => page,
                SliderPages::Tenths => tenth.max(self.step),
                SliderPages::WholeSteps => (tenth / self.step).round().max(1.0) * self.step,
            }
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

    pub(super) fn at(self, fraction: f64) -> f64 {
        let range = self.end - self.start;
        if fraction >= 1.0 {
            self.end
        } else {
            let grid = match self.slider_pages {
                SliderPages::Explicit { drag, .. } => drag,
                SliderPages::Tenths | SliderPages::WholeSteps => self.step,
            };
            self.quantise(fraction.mul_add(range, self.start), grid)
        }
    }

    pub(super) fn snap(self, value: f64) -> f64 {
        self.quantise(value, self.step)
    }

    pub(super) fn commit(self, value: f64) -> f64 {
        // Explicit pointer grids apply during projection, never to keyboard offsets.
        match self.slider_pages {
            SliderPages::Explicit { .. } => self.bound(value),
            SliderPages::Tenths | SliderPages::WholeSteps => self.snap(value),
        }
    }

    fn quantise(self, value: f64, grid: f64) -> f64 {
        let value = self.bound(value);
        if value >= self.end {
            return self.end;
        }
        let distance = value - self.start;
        let steps_per_unit = grid.recip();
        // Divide by whole steps per unit to avoid drifting past decimal thresholds.
        let snapped = if steps_per_unit.is_finite() && steps_per_unit.fract() == 0.0 {
            self.start + (distance * steps_per_unit).round() / steps_per_unit
        } else {
            (distance / grid).round().mul_add(grid, self.start)
        };
        self.bound(snapped)
    }

    pub(super) fn expose(
        self,
        ui: &Ui,
        response: &Response,
        role: Role,
        value: impl Into<Option<f64>>,
        text: &str,
    ) {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(role);
            node.set_min_numeric_value(self.start);
            node.set_max_numeric_value(self.end);
            node.set_numeric_value_step(self.step);
            node.set_numeric_value_jump(self.jump(role));
            node.set_value(text);
            if response.enabled() {
                node.add_action(Action::SetValue);
            }
            let Some(value) = value.into() else { return };
            node.set_numeric_value(value);
            if response.enabled() {
                if value < self.end {
                    node.add_action(Action::Increment);
                }
                if value > self.start {
                    node.add_action(Action::Decrement);
                }
            }
        });
    }

    pub(super) fn adjustment<V: Into<Option<f64>>>(
        self,
        ui: &Ui,
        response: &Response,
        role: Role,
        value: impl FnOnce() -> V,
    ) -> Option<f64> {
        self.adjustment_on(ui, response, role, value, None)
    }

    pub(super) fn adjustment_on<V: Into<Option<f64>>>(
        self,
        ui: &Ui,
        response: &Response,
        role: Role,
        value: impl FnOnce() -> V,
        position_axis: Option<Orientation>,
    ) -> Option<f64> {
        let input = Increments {
            step: self.step,
            page: self.jump(role),
            limits: (role == Role::Slider).then_some((self.start, self.end)),
        };
        let next = input.adjust(ui, response, || value().into(), position_axis)?;
        Some(self.bound(next))
    }
}
