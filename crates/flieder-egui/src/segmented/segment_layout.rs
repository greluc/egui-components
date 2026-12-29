use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{Align, Color32, Galley, Rect, Response, Shape, Stroke, StrokeKind, Ui, Vec2};
use flieder_design::ControlRole;

use super::{Kind, Segment};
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
        let padding = ui.spacing().button_padding * 2.0;
        let width = match kind {
            Kind::Text => (available - padding.x).max(1.0),
            Kind::Numbers => f32::INFINITY,
        };
        let mut common = metrics.minimum.x;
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
            let size = text.size() + padding;
            let natural = if kind == Kind::Numbers {
                text.size().x + padding.y
            } else {
                size.x.min(available)
            };
            let target = Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(
                    natural.ceil().max(metrics.minimum.x),
                    size.y.ceil().max(metrics.minimum.y),
                ),
            );
            common = common.max(target.width());
            cells.push(Cell {
                target,
                surface: Rect::NOTHING,
                text,
                separator: false,
            });
        }
        let mut rows = Vec::new();
        let mut occupied = Vec2::ZERO;
        let mut pending = cells.as_mut_slice();
        while !pending.is_empty() {
            let mut width = 0.0;
            let mut height = 0.0_f32;
            let mut count = 0;
            for cell in pending.iter_mut() {
                if kind == Kind::Numbers {
                    cell.target.set_width(common.max(cell.target.height()));
                }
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

impl Cell {
    pub(super) fn paint(&self, ui: &Ui, enabled: bool, checked: bool, response: &Response) {
        let visuals = ui.style().interact(response);
        let (fill, ink) = if checked {
            ViewTheme::controls(ui.stack()).map_or_else(
                || {
                    (
                        ui.visuals().selection.bg_fill,
                        ui.visuals().selection.stroke.color,
                    )
                },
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
        if enabled && (response.hovered() || response.is_pointer_button_down_on()) {
            let width = if response.is_pointer_button_down_on() {
                2.0
            } else {
                1.0
            };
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
            painter.line_segment(
                [edge.left_bottom(), edge.right_bottom()],
                Stroke::new(2.0, ink),
            );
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
