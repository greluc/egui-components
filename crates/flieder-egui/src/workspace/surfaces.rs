use egui::{Align, Frame, Id, Layout, Margin, RichText, ScrollArea, Stroke, Ui, UiBuilder};
use flieder_design::metrics;

use crate::typography;
use crate::workspace;

pub(super) fn header_frame(ui: &Ui) -> Frame {
    Frame::new()
        .inner_margin(Margin::symmetric(12, 6))
        .fill(workspace::colours(ui).header)
}

/// Gives the project and status their own row with measured room for host commands.
/// Place safety-critical targets on [the protected surface](crate::protected_surface).
pub fn header<R>(
    ui: &mut Ui,
    project: &str,
    context: &str,
    status: &str,
    reserved: f32,
    commands: impl FnOnce(&mut Ui) -> R,
) -> R {
    header_frame(ui)
        .show(ui, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            let gap = ui.spacing().item_spacing.x;
            let text = |ui: &mut Ui| workspace::summary(ui, project, context, status);
            let left = width - reserved - gap;
            if left < width.min(240.0) {
                let result = ui.horizontal_wrapped(commands).inner;
                ui.horizontal_wrapped(text);
                result
            } else {
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(left, ui.spacing().interact_size.y),
                        Layout::left_to_right(Align::Center).with_main_wrap(true),
                        |ui| {
                            ui.set_min_width(left);
                            text(ui);
                        },
                    );
                    ui.horizontal_wrapped(commands).inner
                })
                .inner
            }
        })
        .inner
}

/// Keeps a panel heading visible above an independently scrollable body.
pub fn panel<R>(
    ui: &mut Ui,
    id: Id,
    heading: impl FnOnce(&mut Ui),
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let frame = surface(ui);
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        frame
            .show(ui, |ui| {
                let gap = ui.spacing().item_spacing;
                ui.spacing_mut().item_spacing.y = 0.0;
                Frame::new()
                    .inner_margin(Margin::symmetric(metrics::PANEL_INSET, 0))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.spacing_mut().item_spacing = gap;
                        heading(ui);
                    });
                scroll(ui, id, |ui| {
                    ui.spacing_mut().item_spacing = gap;
                    body(ui)
                })
            })
            .inner
    })
    .inner
}

fn surface(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(Stroke::new(
            ui.visuals().window_stroke.width,
            workspace::colours(ui).frame,
        ))
        .corner_radius(metrics::CONTROL_RADIUS)
}

fn scroll<R>(ui: &mut Ui, id: Id, draw: impl FnOnce(&mut Ui) -> R) -> R {
    ScrollArea::vertical()
        .id_salt(id)
        .min_scrolled_height(1.0)
        .max_height(ui.available_height().max(1.0))
        .auto_shrink([false, false])
        .show(ui, draw)
        .inner
}

/// Places a scrollable selection summary below the inspector's accent rule.
pub fn inspector<R>(ui: &mut Ui, id: Id, draw: impl FnOnce(&mut Ui) -> R) -> R {
    let output = surface(ui)
        .inner_margin(metrics::INSPECTOR_INSET)
        .show(ui, |ui| scroll(ui, id, draw));
    let rect = output.response.rect;
    let width = f32::from(metrics::INSPECTOR_EDGE);
    ui.painter().hline(
        rect.x_range(),
        width.mul_add(0.5, rect.top()),
        Stroke::new(width, workspace::colours(ui).marker),
    );
    output.inner
}

/// Labels the inspected object or selection with a heading and secondary information.
pub fn title(ui: &mut Ui, heading: &str, subtitle: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        super::headings::heading(ui, heading, metrics::DETAIL_TITLE);
        if !subtitle.is_empty() {
            ui.label(RichText::new(subtitle).weak());
        }
    });
}

/// Aligns localised property names with values, wrapping each column independently.
pub fn section(ui: &mut Ui, heading: &str, entries: &[(&str, &str)]) {
    ui.add_space(f32::from(metrics::PANEL_INSET));
    ui.separator();
    let font = typography::semibold(ui.style());
    ui.label(RichText::new(heading).font(font.clone()));
    for &(key, value) in entries {
        let value = RichText::new(value).font(font.clone());
        if ui.available_width() < font.size * 12.0 {
            ui.label(RichText::new(key).weak());
            ui.label(value);
        } else {
            ui.columns(2, |cols| {
                if let [label, output] = cols {
                    label.label(RichText::new(key).weak());
                    output.with_layout(Layout::top_down(Align::RIGHT), |ui| ui.label(value));
                }
            });
        }
    }
}
