//! Apply a resolved palette to an existing egui style without replacing host fonts or spacing.

use egui::style::{ScrollAnimation, WidgetVisuals, Widgets};
use egui::theme::{DefaultStyle, StyleProvider};
use egui::widget_style::{StyleArgs, TextEditStyle, WidgetState};
use egui::{Color32, Context, CornerRadius, Margin, Shadow, Stroke, Style, Vec2};
use flieder_design::{Density, Mode, Palette, Rgb, metrics};

use crate::{NoticeStyle, Severity};

const RADIUS: CornerRadius = CornerRadius::same(metrics::CONTROL_RADIUS);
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
        if let Some(colours) = crate::ViewTheme::current(args.stack).and_then(|v| v.forced_colours)
        {
            field.atom_layout.text_style.color = colour(colours.window.ink);
        }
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
    let layers = p.workspace();
    let width = if p.mode.is_contrast() { 2.0 } else { 1.0 };
    let border = Stroke::new(width, colour(p.border));
    let highlight = Stroke::new(f32::from(metrics::FOCUS_WIDTH), colour(p.accent));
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
        noninteractive: WidgetVisuals {
            weak_bg_fill: colour(layers.header),
            ..widget(p.panel, Stroke::new(width, colour(layers.divider)))
        },
        inactive: widget(p.control, border),
        hovered: if *p == Palette::brand(p.mode) {
            widget(p.selection, border)
        } else {
            widget(p.control, Stroke::new(width, colour(p.accent)))
        },
        active: widget(p.selection, highlight),
        open: widget(p.selection, highlight),
    };
    visuals.panel_fill = colour(p.canvas);
    visuals.window_fill = colour(p.panel);
    visuals.window_stroke = border;
    visuals.weak_text_color = Some(colour(p.secondary));
    visuals.table.header_fill = colour(layers.plot);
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

/// Applies the complete greluc style to a host with installed fonts and providers.
/// Reapply after a mode, density or motion change. Use the returned colours for custom painting.
#[must_use]
pub fn brand(style: &mut Style, mode: Mode, density: Density, motion: Motion) -> Palette {
    let palette = Palette::brand(mode);
    complete(style, &palette, density, motion);
    palette
}

/// Applies a resolved palette to every Flieder style role, retaining fonts and cursor preferences.
/// Validate host overrides before switching the active palette.
pub fn complete(style: &mut Style, palette: &Palette, density: Density, motion: Motion) {
    apply(style, palette);
    layout(style, density, motion);
    let visuals = &mut style.visuals;
    let border = visuals.window_stroke;
    let focus = visuals.widgets.active.bg_stroke;
    visuals.disabled_alpha = 1.0;
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.window_corner_radius = RADIUS;
    visuals.menu_corner_radius = RADIUS;
    visuals.image_loading_spinners = motion == Motion::Standard;
    visuals.ime_composition.active_underline_stroke = focus;
    visuals.ime_composition.inactive_underline_stroke = border;
    visuals.code.stroke = border;
    visuals.grid.stripe_fill = Some(visuals.window_fill);
    let table = &mut visuals.table;
    table.stripe_fill = Some(visuals.window_fill);
    table.hovered_row_fill = Some(visuals.widgets.hovered.bg_fill);
    table.outer_stroke = border;
    table.header_stroke = border;
    table.row_stroke = visuals.widgets.noninteractive.bg_stroke;
    table.column_stroke = visuals.widgets.noninteractive.bg_stroke;
    table.resize_stroke = Some(focus);
    table.corner_radius = RADIUS;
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
        Motion::Standard => (
            f32::from(metrics::TRANSITION_MS) / 1000.0,
            ScrollAnimation::default(),
        ),
        Motion::Reduced => (0.0, ScrollAnimation::none()),
    };
}
