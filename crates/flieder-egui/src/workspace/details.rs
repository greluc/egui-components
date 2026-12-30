use egui::{Id, Rect, TextStyle, Ui, UiBuilder};
use flieder_design::Viewport;

use crate::Action;

/// A stable content target within a list and inspector layout.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Pane {
    /// List, table or canvas.
    #[default]
    List,
    /// Selection-specific properties and commands.
    Inspector,
}

/// Per-view navigation state. Keep the selection and input drafts in the host.
#[derive(Clone, Debug, Default)]
pub struct Details {
    active: Pane,
    restore: bool,
    trigger: Option<Id>,
}

impl Details {
    /// Shows two panes when both fit and a reversible details route otherwise.
    /// Keep the same ID across language, scale and width changes.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        details: &str,
        back: &str,
        mut draw: impl FnMut(&mut Ui, Pane),
    ) {
        let gap = ui.spacing().item_spacing.x;
        let width = ui.available_width();
        let sidebar = (width * 0.26)
            .clamp(300.0, 420.0)
            .max(ui.text_style_height(&TextStyle::Body) * 13.0);
        let dual = matches!(
            Viewport::from_width(width),
            Viewport::Expanded | Viewport::Large | Viewport::Wide
        ) && width - sidebar - gap >= 480.0;
        if !dual {
            let (label, next) = match self.active {
                Pane::List => (details, Pane::Inspector),
                Pane::Inspector => (back, Pane::List),
            };
            let change = ui.add(Action::new(id.with("details"), label));
            self.trigger = Some(change.id);
            if self.restore {
                change.request_focus();
                self.restore = false;
            }
            if change.clicked() {
                self.active = next;
                self.restore = true;
                ui.ctx().request_repaint();
            }
        }
        let area = ui.available_rect_before_wrap();
        if !area.is_positive() {
            return;
        }
        if dual {
            let mut list = area;
            let mut inspector = area;
            inspector.min.x = area.right() - sidebar;
            list.max.x = inspector.left() - gap;
            if ui.layout().prefer_right_to_left() {
                inspector.min.x = area.left();
                inspector.max.x = area.left() + sidebar;
                list.min.x = inspector.right() + gap;
                list.max.x = area.right();
            }
            for (pane, bounds) in [(Pane::List, list), (Pane::Inspector, inspector)] {
                Self::pane(ui, id, pane, bounds, &mut draw);
                let focused = ui
                    .memory(egui::Memory::focused)
                    .filter(|key| Some(*key) != self.trigger)
                    .and_then(|key| ui.ctx().read_response(key));
                if focused.is_some_and(|target| bounds.contains(target.rect.center())) {
                    self.active = pane;
                }
            }
        } else {
            Self::pane(ui, id, self.active, area, &mut draw);
        }
        ui.advance_cursor_after_rect(area);
    }

    fn pane(ui: &mut Ui, id: Id, pane: Pane, bounds: Rect, draw: &mut impl FnMut(&mut Ui, Pane)) {
        let mut child = ui.new_child(UiBuilder::new().scope_id(id.with(pane)).max_rect(bounds));
        child.shrink_clip_rect(bounds);
        draw(&mut child, pane);
    }
}
