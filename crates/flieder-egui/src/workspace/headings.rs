use egui::{Align, Layout, RichText, Stroke, TextStyle, Ui, UiBuilder};
use flieder_design::metrics;

use crate::{typography, workspace};

/// Centres a bounded desktop workspace and keeps a gutter on narrow screens.
pub fn body<R>(ui: &mut Ui, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let area = ui.available_rect_before_wrap();
    let width = area.width().max(0.0);
    let gap = f32::from(metrics::WORKSPACE_GAP);
    let margin = (width * 0.03).clamp(gap, 64.0).min(width * 0.06);
    let content = 2.0f32
        .mul_add(-margin, width)
        .min(f32::from(metrics::WORKSPACE_LIMIT));
    let mut bounds = area.shrink2(egui::vec2((width - content) * 0.5, 0.0));
    bounds.min.y += gap.min(area.height().max(0.0) * 0.1);
    ui.scope_builder(UiBuilder::new().max_rect(bounds), |ui| {
        ui.set_min_width(content);
        draw(ui)
    })
    .inner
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
    let left = width - reserved.max(0.0) - gap;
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
    let result = if left < typography::semibold(ui.style()).size * 22.0 || reserved <= 0.0 {
        ui.vertical(labels);
        if reserved > 0.0 {
            ui.horizontal_wrapped(actions).inner
        } else {
            ui.scope(actions).inner
        }
    } else {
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
    };
    ui.add_space((gap - ui.spacing().item_spacing.y).max(0.0));
    result
}

/// Draws a short localised category in the active theme's accent.
pub fn kicker(ui: &mut Ui, caption: &str) {
    let mut font = typography::semibold(ui.style());
    font.size *= f32::from(metrics::SUPPORT) / f32::from(metrics::BODY);
    ui.label(
        RichText::new(caption)
            .font(font)
            .color(workspace::colours(ui).marker),
    );
}

pub(super) fn heading(ui: &mut Ui, text: &str, size: u8) {
    let mut font = typography::semibold(ui.style());
    font.size *= f32::from(size) / f32::from(metrics::BODY);
    ui.scope(|ui| {
        ui.style_mut().text_styles.insert(TextStyle::Heading, font);
        ui.heading(text);
    });
}
