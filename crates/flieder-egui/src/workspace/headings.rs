use egui::{Align, FontId, Layout, Rect, RichText, Stroke, TextStyle, Ui, UiBuilder};
use flieder_design::metrics;

use crate::{Action, typography, workspace};

/// Space required by a workspace headline and its ordered actions.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct HeadlineSize {
    /// Distance from the cursor before [`body`] to the first content after [`headline`].
    pub height: f32,
    /// Natural single-row width to pass to [`headline`], including action gaps.
    pub reserved: f32,
}

/// Measures a [`body`] with a [`headline`] before committing space to the title.
/// Supply the actions in display order. Draw them once, without additional margins.
#[must_use]
pub fn measure_headline(
    ui: &Ui,
    category: &str,
    title: &str,
    actions: &[Action<'_>],
) -> HeadlineSize {
    let area = ui.available_rect_before_wrap();
    let bounds = body_bounds(area);
    let spacing = ui.spacing().item_spacing;
    let gap = f32::from(metrics::WORKSPACE_GAP);
    let content = bounds.width();
    let (reserved, buttons) = action_rows(ui, actions, content);
    let inline = inline_width(ui, content, reserved);
    let width = inline.unwrap_or(content);
    let text_height = |text: &str, size: u8, wrap: f32| {
        ui.painter()
            .layout(
                text.to_owned(),
                font(ui, size),
                ui.visuals().text_color(),
                wrap,
            )
            .size()
            .y
    };
    let mut labels = text_height(title, metrics::WORKSPACE_TITLE, width);
    if !category.is_empty() {
        labels += text_height(category, metrics::SUPPORT, f32::INFINITY)
            .max(ui.text_style_height(&TextStyle::Small));
    }
    // The inline label column starts at the centre of egui's initial control row.
    let rows = if inline.is_some() {
        ui.spacing()
            .interact_size
            .y
            .mul_add(0.5, labels)
            .max(buttons)
    } else {
        labels + spacing.y + buttons
    };
    HeadlineSize {
        height: bounds.top() - area.top() + rows + gap.max(spacing.y),
        reserved,
    }
}

fn action_rows(ui: &Ui, actions: &[Action<'_>], width: f32) -> (f32, f32) {
    let spacing = ui.spacing().item_spacing;
    let mut reserved = 0.0;
    let mut height = 0.0;
    let mut row = 0.0_f32;
    let mut used = 0.0;
    for action in actions {
        let natural = action.size(ui, f32::INFINITY);
        if used > 0.0 {
            reserved += spacing.x;
            if used + spacing.x + natural.x > width {
                // egui centres each new action scope on the gap after an explicit row break.
                height += spacing.y.mul_add(0.5, row);
                row = 0.0;
                used = 0.0;
            } else {
                used += spacing.x;
            }
        }
        reserved += natural.x;
        used += natural.x;
        let size = if natural.x > width {
            action.size(ui, width)
        } else {
            natural
        };
        row = row.max(size.y);
    }
    (reserved, height + row)
}

fn inline_width(ui: &Ui, width: f32, reserved: f32) -> Option<f32> {
    let left = width - reserved - f32::from(metrics::WORKSPACE_GAP);
    (reserved > 0.0 && left >= typography::semibold(ui.style()).size * 22.0).then_some(left)
}

fn font(ui: &Ui, size: u8) -> FontId {
    let mut font = typography::semibold(ui.style());
    font.size *= f32::from(size) / f32::from(metrics::BODY);
    font
}

/// Centres a bounded desktop workspace and keeps a gutter on narrow screens.
pub fn body<R>(ui: &mut Ui, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let bounds = body_bounds(ui.available_rect_before_wrap());
    ui.scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
        ui.set_min_width(bounds.width());
        draw(ui)
    })
    .inner
}

fn body_bounds(area: Rect) -> Rect {
    let width = area.width().max(0.0);
    let gap = f32::from(metrics::WORKSPACE_GAP);
    let margin = (width * 0.03).clamp(gap, 64.0).min(width * 0.06);
    let content = 2.0f32
        .mul_add(-margin, width)
        .min(f32::from(metrics::WORKSPACE_LIMIT));
    let mut bounds = area.shrink2(egui::vec2((width - content) * 0.5, 0.0));
    bounds.min.y += gap.min(area.height().max(0.0) * 0.1);
    bounds
}

/// Pairs a localised category and title with a measured view selector or action group.
/// Supply the width needed by the group including gaps, or zero for an empty slot.
pub fn headline<R>(
    ui: &mut Ui,
    category: &str,
    title: &str,
    reserved: f32,
    actions: impl FnOnce(&mut Ui) -> R,
) -> R {
    let width = ui.available_width();
    let gap = f32::from(metrics::WORKSPACE_GAP);
    let labels = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
        ui.spacing_mut().interact_size.y = ui.text_style_height(&TextStyle::Small);
        if !category.is_empty() {
            ui.horizontal(|ui| {
                let (rule, _) = ui.allocate_exact_size(egui::vec2(gap, 2.0), egui::Sense::hover());
                ui.painter().hline(
                    rule.x_range(),
                    rule.center().y,
                    Stroke::new(2.0, workspace::colours(ui).marker),
                );
                kicker(ui, category);
            });
        }
        heading(ui, title, metrics::WORKSPACE_TITLE);
    };
    let result = if let Some(left) = inline_width(ui, width, reserved) {
        ui.horizontal(|ui| {
            let spacing = ui.spacing().item_spacing.x;
            ui.spacing_mut().item_spacing.x = gap;
            ui.allocate_ui_with_layout(egui::vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_min_width(left);
                labels(ui);
            });
            ui.spacing_mut().item_spacing.x = spacing;
            ui.horizontal_wrapped(actions).inner
        })
        .inner
    } else {
        ui.vertical(labels);
        if reserved > 0.0 {
            ui.horizontal_wrapped(actions).inner
        } else {
            ui.scope(actions).inner
        }
    };
    ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    result
}

/// Draws a short localised category in the active theme's accent.
pub fn kicker(ui: &mut Ui, caption: &str) {
    let font = font(ui, metrics::SUPPORT);
    ui.label(
        RichText::new(caption)
            .font(font)
            .color(workspace::colours(ui).marker),
    );
}

pub(super) fn heading(ui: &mut Ui, text: &str, size: u8) {
    let font = font(ui, size);
    ui.scope(|ui| {
        ui.style_mut().text_styles.insert(TextStyle::Heading, font);
        ui.heading(text);
    });
}
