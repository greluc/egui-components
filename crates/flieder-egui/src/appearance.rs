//! Apply a resolved palette to an existing egui style without replacing host fonts or spacing.

use egui::style::{ScrollAnimation, WidgetVisuals, Widgets};
use egui::theme::{DefaultStyle, StyleProvider};
use egui::widget_style::{StyleArgs, TextEditStyle, WidgetState};
use egui::{Color32, Context, CornerRadius, Margin, Stroke, Style, Vec2};
use flieder_design::{Density, Palette, Rgb};

use crate::{NoticeStyle, Severity};

const RADIUS: CornerRadius = CornerRadius::same(6);
const PADDING: Margin = Margin::same(12);

/// Converts an opaque semantic colour to the host's egui version.
#[must_use]
pub const fn colour(value: Rgb) -> Color32 {
    Color32::from_rgb(value.red, value.green, value.blue)
}

struct TextField;

impl StyleProvider<TextEditStyle> for TextField {
    fn style(&mut self, args: &StyleArgs<'_>) -> TextEditStyle {
        let mut field: TextEditStyle = DefaultStyle.style(args);
        // egui otherwise reuses the selected glyph colour for the focused frame.
        if args.state == WidgetState::Active {
            let visuals = &args.style.visuals;
            let focus = Stroke::new(
                visuals.selection.stroke.width,
                visuals.widgets.active.bg_stroke.color,
            );
            let frame = &mut field.atom_layout.frame;
            *frame = frame.apply_stroke_and_expansion_without_layout_shift(focus, 0.0);
        }
        field
    }
}

/// Installs Flieder's text field focus treatment once per egui context.
/// This replaces the context's text edit style provider. Call [`apply`] for each palette.
pub fn install(context: &Context) {
    context.replace_widget_theme::<TextEditStyle>(TextField);
}

/// Applies the palette without resetting host interaction and motion preferences.
/// Pair with [`install`] for text fields.
/// Use [`crate::progress::show`] for progress with a separate readable label.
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
    let visuals = &mut style.visuals;
    visuals.dark_mode = p.mode.is_dark();
    visuals.override_text_color = None;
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
    visuals.weak_text_color = Some(colour(p.secondary));
    visuals.table.header_fill = colour(p.panel);
    visuals.table.selected_row_fill = Some(colour(p.selection));
    visuals.selection.bg_fill = colour(p.accent);
    visuals.selection.stroke = Stroke::new(width + 1.0, colour(p.control));
    visuals.hyperlink_color = colour(p.accent);
    visuals.text_cursor.stroke.color = highlight.color;
    visuals.faint_bg_color = colour(p.panel);
    visuals.extreme_bg_color = colour(p.canvas);
    visuals.text_edit_bg_color = Some(colour(p.control));
    visuals.code.bg_color = colour(p.control);
    visuals.code.text_color = Some(colour(p.text));
    visuals.warn_fg_color = colour(p.warning);
    visuals.error_fg_color = colour(p.error);
}

/// Pairs the live message's severity with a legible surface.
#[must_use]
pub const fn notice(palette: &Palette, severity: Severity) -> NoticeStyle {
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
