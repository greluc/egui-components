use std::fmt;

use egui::accesskit::Role;
use egui::{Id, Layout, Painter, Rect, Response, Sense, Ui, UiBuilder, Vec2, WidgetInfo};
use flieder_design::{ControlRole, metrics};

use crate::responsive::Workspace;
use crate::{ControlLayout, Density, ViewTheme, responsive};

/// A protected surface cannot provide a complete, visible target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The host supplied a blank accessible name.
    BlankName,
    /// Two protected commands would have the same accessibility identity.
    DuplicateId,
    /// A dimension is non-finite or smaller than the current control minimum.
    InvalidSize,
    /// The target, its focus ring or the minimum work area would be clipped.
    InsufficientSpace,
    /// The parent or reserved layer is hidden or disabled.
    Unavailable,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::BlankName => "A protected target needs a localised name",
            Self::DuplicateId => "Protected targets need distinct IDs",
            Self::InvalidSize => {
                "Expected finite dimensions at least as large as the control minimum"
            }
            Self::InsufficientSpace => "Insufficient space for the protected surface and work area",
            Self::Unavailable => "The protected surface is hidden or disabled",
        })
    }
}

impl std::error::Error for Error {}

pub(super) fn margin() -> f32 {
    f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH)
}

/// A row or column of independent targets above the work area's modal layer.
pub struct Strip<'ui> {
    ui: &'ui mut Ui,
    minimum: Vec2,
    bounds: Rect,
}

impl Strip<'_> {
    /// Fills the free part of a horizontal strip after reserving the mandatory targets.
    pub fn summary(&mut self, project: &str, context: &str, status: &str) {
        self.free_slot(false, |ui| {
            crate::workspace::summary(ui, project, context, status);
        });
    }

    /// Places ordinary navigation after all mandatory targets have been reserved.
    /// The slot is clipped to the free area and disabled during a modal interaction.
    /// Return events to the caller instead of processing global shortcuts here.
    pub fn remaining<R>(&mut self, draw: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        self.free_slot(true, draw)
    }

    fn free_slot<R>(&mut self, navigation: bool, draw: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        let room = self.ui.available_rect_before_wrap().intersect(self.bounds);
        if !room.is_positive() {
            return None;
        }
        let layout = Layout::left_to_right(egui::Align::Center).with_main_wrap(!navigation);
        let mut child = self
            .ui
            .new_child(UiBuilder::new().max_rect(room).layout(layout));
        child.shrink_clip_rect(room);
        let blocked = navigation && child.memory(|memory| memory.top_modal_layer().is_some());
        if blocked {
            child.disable();
        }
        let output = draw(&mut child);
        self.ui.advance_cursor_after_rect(room);
        (!blocked).then_some(output)
    }

    /// Gives a host-painted button a stable target and accessible name.
    /// The shortcut is descriptive only. Handle input and release in the host.
    ///
    /// # Errors
    /// Rejects blank names, invalid sizes and clipped targets before registering the button.
    pub fn button(
        &mut self,
        id: Id,
        size: Vec2,
        name: &str,
        shortcut: Option<&str>,
        paint: impl FnOnce(&Painter, &Response),
    ) -> Result<Response, Error> {
        if name.trim().is_empty() {
            return Err(Error::BlankName);
        }
        if !size.is_finite() || size.x < self.minimum.x || size.y < self.minimum.y {
            return Err(Error::InvalidSize);
        }
        let (_, rect) = self.ui.allocate_space(size);
        if !self.bounds.contains_rect(rect) {
            return Err(Error::InsufficientSpace);
        }
        let response = self.ui.interact(rect, id, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, response.enabled(), name));
        if let Some(keys) = shortcut.filter(|text| !text.trim().is_empty()) {
            self.ui
                .ctx()
                .accesskit_node_builder(id, |node| node.set_keyboard_shortcut(keys));
        }
        paint(&self.ui.painter().with_clip_rect(rect), &response);
        if response.has_focus() {
            let focus = ViewTheme::controls(self.ui.stack()).map(|pack| pack.focus);
            ViewTheme::paint_focus(self.ui, &response, focus);
        }
        Ok(response)
    }
}

/// Reserves a fixed strip above dialogs and a separately scrolling work area.
/// Supply the inner height in logical points and call once per untransformed viewport.
///
/// # Errors
/// Rejects unavailable, undersized or clipped surfaces and forwards target errors.
pub fn show<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    layout: Layout,
    controls: impl FnOnce(&mut Strip<'_>) -> Result<R, Error>,
    work: impl FnOnce(&mut Ui),
) -> Result<R, Error> {
    reserve(ui, id, height, layout, Workspace::Protected, controls, work)
}

/// Reserves protected targets of at least 48 points above a host-managed dock.
///
/// # Errors
/// Rejects unavailable, invalid or clipped targets and forwards errors from the strip.
pub fn show_docked<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    layout: Layout,
    controls: impl FnOnce(&mut Strip<'_>) -> Result<R, Error>,
    work: impl FnOnce(&mut Ui),
) -> Result<R, Error> {
    reserve(ui, id, height, layout, Workspace::Docked, controls, work)
}

pub(super) fn action_layout(ui: &Ui, workspace: Workspace) -> ControlLayout {
    let mut layout = ControlLayout::new(ui, ControlRole::Action);
    if workspace == Workspace::Docked {
        layout.minimum = layout.minimum.max(Vec2::splat(Density::Touch.target()));
    }
    layout
}

pub(super) fn reserve<R>(
    ui: &mut Ui,
    id: Id,
    height: f32,
    layout: Layout,
    workspace: Workspace,
    controls: impl FnOnce(&mut Strip<'_>) -> Result<R, Error>,
    work: impl FnOnce(&mut Ui),
) -> Result<R, Error> {
    if !ui.is_enabled() || !ui.is_visible() {
        return Err(Error::Unavailable);
    }
    let minimum = action_layout(ui, workspace).minimum;
    if !height.is_finite() || height < minimum.y {
        return Err(Error::InvalidSize);
    }
    let margin = margin();
    let available = ui.available_rect_before_wrap();
    let mut strip = available;
    strip.set_height(margin.mul_add(2.0, height));
    let bounds = strip.shrink(margin);
    if bounds.width() < minimum.x
        || available.bottom() - strip.bottom() < minimum.y
        || !ui.clip_rect().contains_rect(strip)
        || !ui.ctx().content_rect().contains_rect(strip)
    {
        return Err(Error::InsufficientSpace);
    }
    responsive::workspace_at(
        ui,
        id,
        strip.height(),
        &[],
        workspace,
        |ui| {
            if !ui.is_enabled() || !ui.is_visible() {
                return Err(Error::Unavailable);
            }
            let mut child = ui.new_child(UiBuilder::new().max_rect(bounds).layout(layout));
            controls(&mut Strip {
                ui: &mut child,
                minimum,
                bounds,
            })
        },
        work,
    )
}
