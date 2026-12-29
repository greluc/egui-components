use egui::text::{LayoutJob, TextWrapping};
use egui::{Align2, Color32, Rect, Response, Shape, Stroke, Ui};
use flieder_design::ControlRole;

use super::Collection;
use super::collection::Kind;
use super::viewport;
use crate::{ControlLayout, ViewTheme};

const INDENT: f32 = 16.0;

pub(super) struct Geometry {
    pub layout: ControlLayout,
    pub width: f32,
    pub stride: f32,
    pub height: f32,
    pub bar: f32,
    column: f32,
}

impl Geometry {
    pub(super) fn new(ui: &Ui, view: &Collection<'_>, depth: usize) -> Self {
        let layout = ControlLayout::new(ui, ControlRole::TableRow);
        let gap = layout.size.gap;
        let stride = layout.minimum.y + gap;
        let bar = ui
            .spacing()
            .scroll
            .allocated_width()
            .max(ui.spacing().scroll.bar_width);
        let columns = view.columns.len().max(1);
        let cell = layout.minimum.x + gap;
        let indent = if view.kind == Kind::Tree {
            viewport::points(depth, INDENT) + cell
        } else {
            0.0
        };
        let width = (ui.available_width() - bar).max(viewport::points(columns, cell) + indent);
        let column = width / viewport::points(columns, 1.0);
        let header = if view.kind == Kind::Table {
            stride
        } else {
            0.0
        };
        let height = (view.max_height.min(ui.available_height()) - header).max(stride);
        Self {
            layout,
            width,
            stride,
            height,
            bar,
            column,
        }
    }

    pub(super) fn allocate(&self, ui: &mut Ui) -> Rect {
        let (_, rect) = ui.allocate_space(egui::vec2(self.width, self.stride));
        rect.shrink(self.layout.size.gap * 0.5)
    }

    pub(super) fn cell(&self, row: Rect, index: usize) -> Rect {
        let mut cell = row;
        cell.min.x += viewport::points(index, self.column);
        cell.max.x = cell.min.x + self.column - self.layout.size.gap;
        cell
    }

    pub(super) fn branch(&self, rect: &mut Rect, depth: usize) -> Rect {
        let mut symbol = *rect;
        symbol.min.x += viewport::points(depth, INDENT);
        symbol.max.x = symbol.min.x + self.layout.minimum.x;
        rect.min.x = symbol.max.x + self.layout.size.gap;
        symbol
    }

    pub(super) fn text(
        &self,
        ui: &Ui,
        response: &Response,
        label: &str,
        rect: Rect,
        ink: Color32,
        numeric: bool,
    ) {
        let bounds = rect.shrink2(egui::vec2(self.layout.size.gap * 0.5, 0.0));
        let mut job = LayoutJob::simple_singleline(label.to_owned(), self.layout.font.clone(), ink);
        job.wrap = TextWrapping::truncate_at_width(bounds.width().max(0.0));
        let galley = ui.painter().layout_job(job);
        let align = if numeric {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        let pos = align.align_size_within_rect(galley.size(), bounds).min;
        if galley.elided {
            response.clone().on_hover_text(label);
        }
        ui.painter().with_clip_rect(bounds).galley(pos, galley, ink);
    }
}

pub(super) fn focus(ui: &Ui, response: &Response) {
    ViewTheme::paint_focus(
        ui,
        response,
        ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
    );
}

pub(super) fn chevron(ui: &Ui, rect: Rect, direction: egui::Vec2) {
    let radius = rect.width().min(rect.height()) * 0.2;
    let centre = rect.center();
    let across = direction.rot90() * radius;
    let tip = direction * (radius * 0.5);
    let points = vec![centre - across - tip, centre + tip, centre + across - tip];
    ui.painter().add(Shape::line(
        points,
        Stroke::new(2.0, ui.visuals().text_color()),
    ));
}
