use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{Align, Color32, Galley, Rect, Response, Shape, Stroke, StrokeKind, Ui, Vec2};
use flieder_design::{ControlRole, metrics};

use super::{Kind, PreviewState, Segment};
use crate::{ControlLayout, ViewTheme, appearance};

pub(super) struct SegmentLayout {
    pub(super) cells: Vec<Cell>,
    rows: Vec<Rect>,
}

pub(super) struct Cell {
    pub(super) target: Rect,
    surface: Rect,
    pub(super) text: Arc<Galley>,
    separator: bool,
}

impl SegmentLayout {
    pub(super) fn allocate<K>(ui: &mut Ui, kind: Kind, options: &[Segment<'_, K>]) -> Self {
        let role = match kind {
            Kind::Numbers => ControlRole::NumericSegment,
            Kind::Text => ControlRole::TextSegment,
        };
        let metrics = ControlLayout::new(ui, role);
        let available = ui.available_width().max(metrics.minimum.x);
        let mut cells = measure(ui, kind, options, &metrics, available);
        let mut rows = Vec::new();
        let mut occupied = Vec2::ZERO;
        let mut pending = cells.as_mut_slice();
        while !pending.is_empty() {
            let mut width = 0.0;
            let mut height = 0.0_f32;
            let mut count = 0;
            for cell in pending.iter() {
                if count > 0 && width + cell.target.width() > available {
                    break;
                }
                width += cell.target.width();
                height = height.max(cell.target.height());
                count += 1;
            }
            let (line, remaining) = pending.split_at_mut(count);
            let mut cursor = egui::pos2(0.0, occupied.y);
            if !rows.is_empty() {
                cursor.y += metrics.size.gap;
            }
            let mut row = Rect::NOTHING;
            for cell in line {
                cell.separator = cursor.x > 0.0;
                cell.target = Rect::from_min_size(cursor, egui::vec2(cell.target.width(), height));
                cell.surface = metrics.surface(cell.target);
                row = row.union(cell.surface);
                if kind == Kind::Numbers {
                    let inset = cell.surface.top() - cell.target.top();
                    cell.surface = cell.surface.shrink2(egui::vec2(inset, 0.0));
                }
                cursor.x += cell.target.width();
            }
            rows.push(row);
            occupied = occupied.max(egui::vec2(width, cursor.y + height));
            pending = remaining;
        }
        let (_, allocated) = ui.allocate_space(occupied);
        let offset = allocated.min.to_vec2();
        for cell in &mut cells {
            cell.target = cell.target.translate(offset);
            cell.surface = cell.surface.translate(offset);
        }
        for row in &mut rows {
            *row = row.translate(offset);
            ui.painter()
                .rect_filled(*row, 0, ui.visuals().widgets.inactive.bg_fill);
        }
        Self { cells, rows }
    }

    pub(super) fn borders(&self, ui: &Ui) {
        let stroke = ui.visuals().widgets.inactive.bg_stroke;
        for row in &self.rows {
            ui.painter()
                .rect_stroke(*row, 0, stroke, StrokeKind::Inside);
        }
        for cell in &self.cells {
            if cell.separator {
                ui.painter().line_segment(
                    [
                        egui::pos2(cell.target.left(), cell.surface.top()),
                        egui::pos2(cell.target.left(), cell.surface.bottom()),
                    ],
                    stroke,
                );
            }
        }
    }
}

fn measure<K>(
    ui: &Ui,
    kind: Kind,
    options: &[Segment<'_, K>],
    metrics: &ControlLayout,
    available: f32,
) -> Vec<Cell> {
    let mut padding = ui.spacing().button_padding * 2.0;
    padding.y += metrics.size.target - metrics.size.visual;
    if kind == Kind::Numbers {
        padding.x = padding.y;
    }
    let width = (available - padding.x).max(1.0);
    let mut common = metrics.minimum;
    let mut cells = Vec::with_capacity(options.len());
    for option in options {
        let mut job = LayoutJob::simple(
            option.caption(),
            metrics.font.clone(),
            Color32::PLACEHOLDER,
            width,
        );
        job.halign = Align::Center;
        let text = ui.painter().layout_job(job);
        let mut size = (text.size() + padding).ceil().max(metrics.minimum);
        size.x = size.x.min(available);
        common = common.max(size);
        cells.push(Cell {
            target: Rect::from_min_size(egui::Pos2::ZERO, size),
            surface: Rect::NOTHING,
            text,
            separator: false,
        });
    }
    if kind == Kind::Numbers {
        common.x = common.x.max(common.y).min(available);
        for cell in &mut cells {
            cell.target = Rect::from_min_size(egui::Pos2::ZERO, common);
        }
    }
    cells
}

impl Cell {
    pub(super) fn paint(
        &self,
        ui: &Ui,
        available: bool,
        checked: bool,
        response: &Response,
        state: Option<PreviewState>,
    ) {
        let widgets = &ui.visuals().widgets;
        let visuals = match state {
            None => ui.style().interact(response),
            Some(PreviewState::Rest) => &widgets.inactive,
            Some(PreviewState::Hovered) => &widgets.hovered,
            Some(PreviewState::Pressed | PreviewState::Focused) => &widgets.active,
            Some(PreviewState::Disabled) => &widgets.noninteractive,
        };
        let enabled = available && state != Some(PreviewState::Disabled);
        let hovered = state.map_or_else(|| response.hovered(), |s| s == PreviewState::Hovered);
        let pressed = state.map_or_else(
            || response.is_pointer_button_down_on(),
            |s| s == PreviewState::Pressed,
        );
        let (fill, ink) = if checked {
            ViewTheme::controls(ui.stack()).map_or_else(
                || (widgets.active.weak_bg_fill, ui.visuals().text_color()),
                |pack| {
                    (
                        appearance::colour(pack.selection.fill),
                        appearance::colour(pack.selection.ink),
                    )
                },
            )
        } else {
            (visuals.bg_fill, visuals.text_color())
        };
        let painter = ui.painter();
        painter.rect_filled(self.surface, 0, fill);
        if enabled && (hovered || pressed) {
            let width = if pressed { 2.0 } else { 1.0 };
            painter.rect_stroke(
                self.surface.shrink(2.0),
                0,
                Stroke::new(width, ink),
                StrokeKind::Inside,
            );
        }
        let origin = self.surface.center() - self.text.rect.center().to_vec2();
        painter.galley(origin, Arc::clone(&self.text), ink);
        let edge = self.surface.shrink(4.0);
        if checked {
            let width = f32::from(metrics::PANEL_TAB);
            let marker = crate::workspace::colours(ui).marker;
            let y = width.mul_add(
                -0.5,
                self.surface.bottom() - widgets.inactive.bg_stroke.width,
            );
            painter.hline(edge.x_range(), y, Stroke::new(width, marker));
        }
        if !enabled {
            painter.extend(Shape::dashed_line(
                &[edge.left_top(), edge.right_top()],
                Stroke::new(1.0, ink),
                4.0,
                3.0,
            ));
        }
    }
}
