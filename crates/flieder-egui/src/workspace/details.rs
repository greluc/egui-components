use egui::accesskit::{self, TreeId};
use egui::{Event, Id, Memory, Rect, TextStyle, Ui, UiBuilder, UiKind};
use flieder_design::{Viewport, metrics};

use crate::{Action, ViewTheme, collections};

/// A stable content target within a list and inspector layout.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Pane {
    /// List, table or canvas.
    #[default]
    List,
    /// Selection-specific properties and commands.
    Inspector,
}

/// Initial scroll position when opening narrow details.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum InspectorPlacement {
    /// Scroll only as far as needed to reveal the return command.
    #[default]
    Reveal,
    /// Align the return command's focus ring with the top of the viewport.
    Top,
}

/// Per-view navigation state. Keep the selection and input drafts in the host.
#[derive(Clone, Debug, Default)]
pub struct Details {
    active: Pane,
    restore: bool,
    trigger: Option<Id>,
    origin: Option<Origin>,
    inspector_disabled: bool,
    inspector_placement: InspectorPlacement,
}

impl Details {
    /// Opens a narrow route and restores focus to its command or originating list item.
    /// Call after drawing the list and keep the opener's ID stable across languages.
    pub const fn select(&mut self, pane: Pane) {
        if self.inspector_disabled && matches!(pane, Pane::Inspector) {
            return;
        }
        self.active = pane;
        self.restore = true;
    }

    /// Sets the one-time placement of the return command in the enclosing scroll area.
    pub const fn set_inspector_placement(&mut self, placement: InspectorPlacement) {
        self.inspector_placement = placement;
    }

    /// Enables the narrow details route, available by default.
    /// Disabling it returns to the list and leaves the wide inspector's contents to the host.
    pub const fn set_inspector_enabled(&mut self, enabled: bool) {
        self.inspector_disabled = !enabled;
        if !enabled && matches!(self.active, Pane::Inspector) {
            self.select(Pane::List);
        }
    }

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
        let gap = f32::from(metrics::WORKSPACE_GAP);
        let width = ui.available_width();
        let maximum = f32::from(metrics::INSPECTOR_MAX);
        let sidebar = (width * maximum / f32::from(metrics::WORKSPACE_LIMIT))
            .clamp(f32::from(metrics::INSPECTOR_MIN), maximum)
            .max(ui.text_style_height(&TextStyle::Body) * 13.0);
        let dual = matches!(
            Viewport::from_width(width),
            Viewport::Expanded | Viewport::Large | Viewport::Wide
        ) && width - sidebar - gap >= 480.0;
        if !dual {
            self.single(ui, id, details, back, &mut draw);
            return;
        }
        let area = ui.available_rect_before_wrap();
        if !area.is_positive() {
            return;
        }
        self.restore = false;
        self.origin = None;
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
                .memory(Memory::focused)
                .filter(|key| Some(*key) != self.trigger)
                .and_then(|key| ui.ctx().read_response(key));
            if (pane == Pane::List || !self.inspector_disabled)
                && focused.is_some_and(|target| bounds.contains(target.rect.center()))
            {
                self.active = pane;
            }
        }
        ui.advance_cursor_after_rect(area);
    }

    fn single(
        &mut self,
        ui: &mut Ui,
        id: Id,
        details: &str,
        back: &str,
        draw: &mut impl FnMut(&mut Ui, Pane),
    ) {
        let (label, next) = match self.active {
            Pane::List => (details, Pane::Inspector),
            Pane::Inspector => (back, Pane::List),
        };
        let change = ui.add_enabled(
            !self.inspector_disabled,
            Action::new(id.with("details"), label),
        );
        self.trigger = Some(change.id);
        let area = ui.available_rect_before_wrap();
        if area.is_positive() {
            Self::pane(ui, id, self.active, area, draw);
            ui.advance_cursor_after_rect(area);
        }
        let list = id.with(Pane::List);
        if self.restore && ui.is_enabled() && ui.memory(|m| m.allows_interaction(ui.layer_id())) {
            self.restore = false;
            let restored = self.active == Pane::List
                && self
                    .origin
                    .take()
                    .is_some_and(|origin| origin.restore(ui, list));
            if !restored && change.enabled() {
                change.request_focus();
                if Origin::can_scroll(ui) {
                    let target = ViewTheme::focus_rect(&change);
                    let align_top = self.active == Pane::Inspector
                        && self.inspector_placement == InspectorPlacement::Top;
                    let preferred = if align_top {
                        ui.clip_rect().top() - target.top()
                    } else {
                        0.0
                    };
                    reveal(ui, target, preferred);
                }
            }
        }
        if self.active == Pane::List {
            self.origin = Origin::capture(ui, list);
        }
        if change.clicked() {
            self.select(next);
            ui.ctx().request_repaint();
        }
    }

    fn pane(ui: &mut Ui, id: Id, pane: Pane, bounds: Rect, draw: &mut impl FnMut(&mut Ui, Pane)) {
        let mut child = ui.new_child(UiBuilder::new().scope_id(id.with(pane)).max_rect(bounds));
        child.shrink_clip_rect(bounds);
        draw(&mut child, pane);
    }
}

#[derive(Clone, Copy, Debug)]
struct Origin {
    anchor: Id,
    focus: Id,
    inset: Option<f32>,
}

impl Origin {
    fn capture(ui: &Ui, list: Id) -> Option<Self> {
        let layer = ui.layer_id();
        let clicked = ui.ctx().viewport(|view| {
            view.interact_widgets.clicked.or_else(|| {
                let target = view.input.events.iter().find_map(|event| {
                    if let Event::AccessKitActionRequest(request) = event
                        && request.target_tree == TreeId::ROOT
                        && request.action == accesskit::Action::Click
                    {
                        Some(request.target_node)
                    } else {
                        None
                    }
                })?;
                view.this_pass
                    .widgets
                    .get_layer(layer)
                    .find(|widget| widget.id.accesskit_id() == target)
                    .map(|widget| widget.id)
            })
        });
        let focused = ui.memory(Memory::focused);
        let active = focused.and_then(|id| collections::active_descendant(ui, id));
        // A collection owns keyboard focus while its active descendant anchors scrolling.
        let (focus, anchor) = match (focused, active) {
            (Some(owner), Some(item)) if clicked.is_none_or(|id| Self::opens(ui, id, item)) => {
                (owner, item)
            }
            _ => {
                let id = clicked.or(focused)?;
                (id, id)
            }
        };
        let target = Self::bounds(ui, list, focus, anchor)?;
        Some(Self {
            focus,
            anchor,
            inset: Self::can_scroll(ui).then(|| target.top() - ui.clip_rect().top()),
        })
    }

    fn opens(ui: &Ui, clicked: Id, item: Id) -> bool {
        // A pointer activates a table row, while an assistive click can target a cell.
        clicked == item
            || ui.ctx().viewport(|view| {
                let widgets = &view.this_pass.widgets;
                widgets
                    .get(item)
                    .is_some_and(|widget| widget.parent_id == clicked)
                    || widgets
                        .get(clicked)
                        .is_some_and(|widget| widget.parent_id == item)
            })
    }

    fn bounds(ui: &Ui, list: Id, focus: Id, anchor: Id) -> Option<Rect> {
        ui.ctx().viewport(|view| {
            let widgets = &view.this_pass.widgets;
            let (layer, start) = widgets.order(list)?;
            let (owner, position) = widgets.order(focus)?;
            let control = widgets.get(focus)?;
            let target = widgets.get(anchor)?;
            // Read immediately after the list, before any following siblings are drawn.
            (owner == layer
                && position > start
                && control.visible
                && control.enabled
                && control.sense.is_focusable()
                && target.layer_id == layer
                && target.visible
                && target.enabled)
                .then_some(target.rect)
        })
    }

    fn can_scroll(ui: &Ui) -> bool {
        ui.stack()
            .iter()
            .any(|entry| entry.kind() == Some(UiKind::ScrollArea))
    }

    fn restore(self, ui: &Ui, list: Id) -> bool {
        if self.focus != self.anchor
            && collections::active_descendant(ui, self.focus) != Some(self.anchor)
        {
            return false;
        }
        let Some(target) = Self::bounds(ui, list, self.focus, self.anchor) else {
            return false;
        };
        if let Some(inset) = self.inset
            && Self::can_scroll(ui)
        {
            reveal(ui, target, ui.clip_rect().top() + inset - target.top());
        }
        // Focus after drawing so the opening key cannot activate the restored row.
        ui.memory_mut(|memory| memory.request_focus(self.focus));
        ui.ctx().request_repaint();
        true
    }
}

fn reveal(ui: &Ui, target: Rect, preferred: f32) {
    let clip = ui.clip_rect();
    let top = clip.top() - target.top();
    let bottom = clip.bottom() - target.bottom();
    let delta = preferred.clamp(top, bottom.max(top));
    // Match the physical pixel grid of egui's scroll content at fractional scales.
    let scale = ui.ctx().pixels_per_point();
    ui.scroll_with_delta(egui::vec2(0.0, (delta * scale).round() / scale));
}
