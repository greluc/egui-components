//! Session capabilities for the native examples without a platform device monitor.

use egui::{Context, Event, TouchPhase};
use flieder_egui::design::{Capabilities, Density, DensityPreference};

#[derive(Clone, Copy, Default)]
pub(super) struct Sizing {
    pub(super) devices: Capabilities,
    pub(super) saved: DensityPreference,
}

impl Sizing {
    pub(super) const fn density(self) -> Density {
        self.saved.resolve(self.devices, Density::Comfortable)
    }

    /// Keep a press on its displayed target and resize after release.
    pub(super) fn observe(&mut self, ctx: &Context) {
        let next = ctx.input(|input| {
            let mut mouse = matches!(self.devices, Capabilities::Precise | Capabilities::Hybrid);
            let mut touch = self.devices.has_touch();
            for event in &input.raw.events {
                if matches!(event, Event::WindowFocused(false)) {
                    mouse = false;
                    touch = false;
                } else if matches!(event, Event::MouseMoved(_)) {
                    mouse = true;
                } else if matches!(
                    event,
                    Event::Touch {
                        phase: TouchPhase::End,
                        ..
                    }
                ) && !input.any_touches()
                {
                    touch = true;
                }
            }
            match (mouse, touch) {
                (false, false) => Capabilities::Unknown,
                (true, false) => Capabilities::Precise,
                (false, true) => Capabilities::Touch,
                (true, true) => Capabilities::Hybrid,
            }
        });
        if next != self.devices {
            self.devices = next;
            ctx.request_repaint();
        }
    }
}
