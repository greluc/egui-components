use egui::style::WidgetVisuals;
use egui::{Response, Stroke, StrokeKind, Ui, UiBuilder, UiStackInfo};
use flieder_design::metrics;

use crate::ViewTheme;
use crate::segmented::PreviewState;

const SAMPLE: &str = "flieder.input-preview";

struct Sample {
    state: PreviewState,
    resting: WidgetVisuals,
}

/// Paints a non-interactive sample of standard fields with their normal names and values.
/// Use distinct field identities for each sample. Radio feedback follows the active option.
pub fn preview(ui: &mut Ui, state: PreviewState, draw: impl FnOnce(&mut Ui)) {
    let info = UiStackInfo::default().with_tag_value(
        SAMPLE,
        Sample {
            state,
            resting: ui.visuals().widgets.inactive,
        },
    );
    ui.scope_builder(UiBuilder::new().ui_stack_info(info), |ui| {
        let opacity = ui.opacity();
        ui.disable();
        if state != PreviewState::Disabled {
            ui.set_opacity(opacity);
        }
        let widgets = &mut ui.visuals_mut().widgets;
        widgets.inactive = match state {
            PreviewState::Hovered => widgets.hovered,
            PreviewState::Focused | PreviewState::Pressed => widgets.active,
            PreviewState::Disabled | PreviewState::Rest => widgets.inactive,
        };
        draw(ui);
    });
}

fn sample(ui: &Ui) -> Option<&Sample> {
    ui.stack()
        .iter()
        .find_map(|node| node.tags().get_downcast::<Sample>(SAMPLE))
}

pub(super) fn state(ui: &Ui) -> Option<PreviewState> {
    sample(ui).map(|s| s.state)
}

pub(super) fn resting(ui: &Ui) -> &WidgetVisuals {
    sample(ui).map_or_else(|| &ui.visuals().widgets.inactive, |s| &s.resting)
}

pub(super) fn unavailable(ui: &Ui) -> bool {
    !ui.is_enabled() && state(ui).is_none_or(|state| state == PreviewState::Disabled)
}

impl ViewTheme {
    pub(crate) fn paint_input(ui: &Ui, response: &Response, framed: bool) {
        let sample = state(ui);
        let pressed = sample.map_or_else(
            || response.is_pointer_button_down_on(),
            |s| s == PreviewState::Pressed,
        );
        let hovered = sample.map_or_else(|| response.hovered(), |s| s == PreviewState::Hovered);
        let widgets = &ui.visuals().widgets;
        let focus = sample.map_or_else(|| response.has_focus(), |s| s == PreviewState::Focused);
        let rest = resting(ui);
        let distinct_border =
            widgets.hovered.bg_stroke != rest.bg_stroke && !widgets.hovered.bg_stroke.is_empty();
        let native_hover =
            framed && !focus && (distinct_border || widgets.hovered.bg_fill != rest.bg_fill);
        if pressed || (hovered && !native_hover) {
            let ink = if pressed {
                widgets.active.fg_stroke.color
            } else if !distinct_border {
                widgets.hovered.fg_stroke.color
            } else {
                widgets.hovered.bg_stroke.color
            };
            let width = if pressed {
                f32::from(metrics::FOCUS_WIDTH)
            } else {
                widgets.hovered.bg_stroke.width.max(1.0)
            };
            ui.painter().rect_stroke(
                response.rect,
                widgets.hovered.corner_radius,
                Stroke::new(width, ink),
                StrokeKind::Inside,
            );
        }
        if focus {
            Self::paint_focus(
                ui,
                response,
                Self::controls(ui.stack()).map(|pack| pack.focus),
            );
        }
    }
}
