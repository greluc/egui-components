//! Related work areas that reflow with the available space.

mod split;
mod toolbar;
use egui::{Area, Id, Order, Rect, ScrollArea, Sense, Ui, UiBuilder, UiKind, UiStackInfo};
use flieder_design::Viewport;
pub use split::{Axis, Panes, Split};
pub use toolbar::{Toolbar, ToolbarLayout};

use crate::{ViewTheme, status};

const WORKSPACE: &str = "flieder.workspace";

pub(crate) fn modal_bounds(parent: &Ui) -> Rect {
    parent
        .stack()
        .iter()
        .find_map(|node| node.tags().get_downcast::<Rect>(WORKSPACE))
        .copied()
        .unwrap_or_else(|| parent.ctx().content_rect())
}

/// Arranges related panes in reading order with stable child identities across reflow.
/// Supply distinct viewport-wide IDs and a minimum width including translated copy and padding.
pub fn panes(ui: &mut Ui, minimum: f32, ids: &[Id], mut draw: impl FnMut(&mut Ui, Id)) {
    let count = Viewport::columns(
        ui.available_width(),
        minimum,
        ui.spacing().item_spacing.x,
        ids.len(),
    );
    let mut show = |ui: &mut Ui, id| {
        ui.scope_builder(UiBuilder::new().scope_id(id), |ui| draw(ui, id));
    };
    if count <= 1 {
        for &id in ids {
            show(ui, id);
        }
    } else {
        for row in ids.chunks(count) {
            ui.columns(count, |columns| {
                for (column, &id) in columns.iter_mut().zip(row) {
                    show(column, id);
                }
            });
        }
    }
}

/// Shows just the active task when the saved panes would need more than one row.
/// Give each pane a stable ID and retain the full arrangement in the host.
pub fn tasks(ui: &mut Ui, minimum: f32, ids: &[Id], active: Id, draw: impl FnMut(&mut Ui, Id)) {
    let count = Viewport::columns(
        ui.available_width(),
        minimum,
        ui.spacing().item_spacing.x,
        ids.len(),
    );
    let visible = if count < ids.len() {
        ids.iter()
            .find(|id| **id == active)
            .or_else(|| ids.first())
            .map_or(&[] as &[Id], std::slice::from_ref)
    } else {
        ids
    };
    panes(ui, minimum, visible, draw);
}

/// Reserves an unobstructed command strip, passive text lines and a separately scrolling task.
/// Measure the strip for the translated controls and reserve it only for always-available actions.
pub fn workspace<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    readouts: &[&str],
    fixed: impl FnOnce(&mut Ui) -> R,
    work: impl FnOnce(&mut Ui),
) -> R {
    workspace_at(ui, id, height, readouts, Workspace::Scrollable, fixed, work)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Workspace {
    Scrollable,
    Protected,
    Docked,
}

pub(crate) fn workspace_at<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    readouts: &[&str],
    workspace: Workspace,
    fixed: impl FnOnce(&mut Ui) -> R,
    work: impl FnOnce(&mut Ui),
) -> R {
    let available = ui.available_rect_before_wrap();
    let strip = Rect::from_min_size(
        available.min,
        egui::vec2(
            available.width(),
            height.clamp(0.0, available.height().max(0.0)),
        ),
    );
    let style = ui.style().clone();
    let mut bounds = available;
    bounds.min.y = strip.bottom();
    let info = UiStackInfo::default().with_tag_value(WORKSPACE, bounds);
    ui.scope_builder(UiBuilder::new().scope_id(id).ui_stack_info(info), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(strip.height());
        for (index, line) in readouts.iter().enumerate() {
            status::line(ui, id.with(index), line);
        }
        if workspace == Workspace::Docked {
            ui.set_style(style.clone());
            ui.shrink_clip_rect(bounds);
            work(ui);
            return;
        }
        // The scroll reveal margin is independent of the gap between controls.
        ScrollArea::vertical()
            .min_scrolled_height(1.0)
            .max_height(ui.available_height().max(1.0))
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.scope(|ui| {
                    ui.set_style(style.clone());
                    work(ui);
                });
            });
    });
    let order = match workspace {
        Workspace::Scrollable => Order::Foreground,
        Workspace::Protected | Workspace::Docked => Order::TOP,
    };
    let area = Area::new(id.with("commands"))
        .info(ViewTheme::detached_info(ui, UiKind::TopPanel))
        .order(order)
        .movable(false)
        .fixed_pos(strip.min)
        .constrain(false)
        .default_size(strip.size())
        .fade_in(false)
        .sense(Sense::hover());
    ui.ctx().move_to_top(area.layer());
    area.show(ui.ctx(), |ui| {
        ui.set_style(style);
        ui.set_clip_rect(strip);
        ui.set_max_size(strip.size());
        ui.set_min_size(strip.size());
        let surface = if order == Order::TOP {
            crate::workspace::colours(ui).header
        } else {
            ui.visuals().panel_fill
        };
        ui.painter().rect_filled(strip, 0, surface);
        fixed(ui)
    })
    .inner
}

/// Returns the available extent after reserving both non-overlay scroll bars.
#[must_use]
pub fn scroll_space(ui: &Ui) -> egui::Vec2 {
    let width = ui.spacing().scroll.allocated_width();
    (ui.available_size() - egui::Vec2::splat(width)).max(egui::Vec2::ZERO)
}
