use std::sync::LazyLock;

use egui::{Color32, Pos2, Response, RichText, Stroke, TextStyle, Ui, Vec2, vec2};
use flieder_design::{ErrorMarker, Mode, Palette, Rgb};

use crate::feedback::Badge;
use crate::{ViewTheme, appearance, reading};

impl ViewTheme {
    pub(crate) fn error_marker(ui: &Ui) -> Option<ErrorMarker> {
        let visuals = ui.visuals();
        let palette = if let Some(view) = Self::current(ui.stack()) {
            if view.forced_colours.is_some() {
                return None;
            }
            &view.palette
        } else {
            // Unscoped egui styles carry only the resolved colours.
            static NEUTRAL: LazyLock<Palette> =
                LazyLock::new(|| Palette::new(Mode::LightContrast, Rgb::VIOLET));
            if visuals.dark_mode
                || visuals.panel_fill != appearance::colour(NEUTRAL.canvas)
                || visuals.window_fill != appearance::colour(NEUTRAL.panel)
                || visuals.warn_fg_color != appearance::colour(NEUTRAL.warning)
                || visuals.text_color() != appearance::colour(NEUTRAL.text)
            {
                return None;
            }
            &NEUTRAL
        };
        if visuals.error_fg_color != appearance::colour(palette.error) {
            return None;
        }
        palette.error_marker()
    }

    pub(crate) fn error_message(ui: &mut Ui, marker: ErrorMarker, text: RichText) -> Response {
        Self::with_error_symbol(ui, marker, &TextStyle::Body, |ui| reading::label(ui, text))
    }

    pub(crate) fn with_error_symbol(
        ui: &mut Ui,
        marker: ErrorMarker,
        style: &TextStyle,
        label: impl FnOnce(&mut Ui) -> Response,
    ) -> Response {
        ui.horizontal_top(|ui| {
            let size = ui.text_style_height(style);
            if ui.available_width() >= 2.0_f32.mul_add(size, ui.spacing().item_spacing.x) {
                let (_, rect) = ui.allocate_space(Vec2::splat(size));
                ui.painter().circle_filled(
                    rect.center(),
                    size * 0.5,
                    appearance::colour(marker.fill),
                );
                cross(ui, rect.center(), size, appearance::colour(marker.ink));
            }
            label(ui)
        })
        .inner
    }
}

impl Badge<'_> {
    pub(crate) fn marker_width(ui: &Ui) -> f32 {
        ui.text_style_height(&TextStyle::Body) + ui.spacing().item_spacing.x
    }

    pub(crate) fn symbol(ui: &mut Ui, ink: Color32) {
        let size = ui.text_style_height(&TextStyle::Body);
        let (_, rect) = ui.allocate_space(Vec2::splat(size));
        let stroke = Stroke::new((size / 10.0).max(1.0), ink);
        ui.painter()
            .circle_stroke(rect.center(), (size - stroke.width) * 0.5, stroke);
        cross(ui, rect.center(), size, ink);
    }
}

fn cross(ui: &Ui, centre: Pos2, size: f32, ink: Color32) {
    // The diagonals span a third of the disc diameter.
    let half = size / 6.0;
    let stroke = Stroke::new((size / 9.0).max(1.0), ink);
    for delta in [vec2(half, half), vec2(half, -half)] {
        ui.painter()
            .line_segment([centre - delta, centre + delta], stroke);
    }
}
