//! Apply a resolved palette to an existing egui style without replacing host fonts or spacing.

use egui::style::{ScrollAnimation, WidgetVisuals, Widgets};
use egui::{Color32, CornerRadius, Margin, Stroke, Style, Vec2, Visuals};
use egui_design::{Density, Palette, Rgb};

use crate::{NoticeStyle, Severity};

const RADIUS: CornerRadius = CornerRadius::same(6);
const PADDING: Margin = Margin::same(12);

/// Converts an opaque semantic colour to the host's egui version.
#[must_use]
pub fn colour(value: Rgb) -> Color32 {
    Color32::from_rgb(value.red, value.green, value.blue)
}

/// Maps all standard widget states and selection to the resolved roles.
pub fn apply(style: &mut Style, palette: &Palette) {
    let p = palette;
    let width = if p.mode.is_contrast() { 2.0 } else { 1.0 };
    let border = Stroke::new(width, colour(p.border));
    let highlight = Stroke::new(2.0, colour(p.accent));
    let widget = |fill: Rgb, outline| WidgetVisuals {
        bg_fill: colour(fill),
        weak_bg_fill: colour(fill),
        bg_stroke: outline,
        corner_radius: RADIUS,
        fg_stroke: Stroke::new(width, colour(p.text)),
        expansion: 0.0,
    };
    let mut visuals = if p.mode.is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.widgets = Widgets {
        noninteractive: widget(p.panel, border),
        inactive: widget(p.control, border),
        hovered: widget(p.control, Stroke::new(width, colour(p.accent))),
        active: widget(p.selection, highlight),
        open: widget(p.selection, highlight),
    };
    visuals.panel_fill = colour(p.canvas);
    visuals.window_fill = colour(p.panel);
    visuals.window_stroke = border;
    visuals.window_corner_radius = RADIUS;
    visuals.menu_corner_radius = RADIUS;
    visuals.weak_text_color = Some(colour(p.secondary));
    visuals.selection.bg_fill = colour(p.selection);
    visuals.selection.stroke = highlight;
    visuals.hyperlink_color = colour(p.accent);
    visuals.text_cursor.stroke = highlight;
    visuals.faint_bg_color = colour(p.panel);
    visuals.extreme_bg_color = colour(p.canvas);
    visuals.text_edit_bg_color = Some(colour(p.control));
    visuals.code.bg_color = colour(p.control);
    visuals.code.text_color = Some(colour(p.text));
    visuals.warn_fg_color = colour(p.warning);
    visuals.error_fg_color = colour(p.error);
    style.visuals = visuals;
}

/// Pairs the live message's severity with a legible surface.
#[must_use]
pub fn notice(palette: &Palette, severity: Severity) -> NoticeStyle {
    let ink = match severity {
        Severity::Warning => palette.warning,
        Severity::Error => palette.error,
    };
    NoticeStyle {
        background: colour(palette.panel),
        foreground: colour(ink),
        padding: PADDING,
        radius: RADIUS,
    }
}

/// Transition policy, independent of colour and contrast.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Motion {
    /// Short feedback transitions.
    #[default]
    Standard,
    /// Immediate state changes and scrolling.
    Reduced,
}

/// Sets the target size, spacing and transition policy without modifying colours.
pub fn layout(style: &mut Style, density: Density, motion: Motion) {
    let size = density.target();
    let gap = density.gap();
    style.spacing.interact_size = Vec2::splat(size);
    style.spacing.item_spacing = Vec2::splat(gap);
    style.spacing.button_padding = egui::vec2(gap, 4.0);
    (style.animation_time, style.scroll_animation) = match motion {
        Motion::Standard => (0.12, ScrollAnimation::default()),
        Motion::Reduced => (0.0, ScrollAnimation::none()),
    };
}
