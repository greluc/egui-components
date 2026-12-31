use egui::accesskit::Role;
use egui::{AsIdSalt, Id, Layout, Rect, Response, ScrollArea, Sense, Ui, UiBuilder};

use super::geometry::Geometry;
use super::viewport;
use super::{
    Column, IndexedFrame, Request, RowMenu, Selection, Sort, State, header, keyboard, row,
};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Kind {
    Table,
    List,
    Tree,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum RowStyle {
    Plain,
    Striped,
}
type Decorate<'a> = &'a dyn for<'text> Fn(usize, usize, &'text str) -> super::Cell<'text>;
type RowName<'a> = &'a dyn Fn(&[&str]) -> String;

/// A named virtual view with one keyboard focus stop.
#[must_use]
pub struct Collection<'a> {
    pub(super) id: Id,
    pub(super) kind: Kind,
    pub(super) columns: &'a [Column<'a>],
    pub(super) max_height: f32,
    pub(super) removable: bool,
    pub(super) menu: bool,
    pub(super) cells: bool,
    pub(super) decorate: Option<Decorate<'a>>,
    pub(super) stripe: RowStyle,
    pub(super) selected_description: Option<&'a str>,
    pub(super) row_name: Option<RowName<'a>>,
    label: &'a str,
}

/// Host commands raised by a collection in this frame.
#[non_exhaustive]
pub struct Outcome<K> {
    /// Response of the composite control.
    pub response: Response,
    /// Object activated by Enter or a double click.
    pub opened: Option<K>,
    /// Requested order to apply with [`State::sort_by`].
    pub sort: Option<Sort>,
    /// Focus, selection and removal gestures in input order.
    pub requests: Vec<Request<K>>,
    /// Requested menu placement when [`Collection::with_menu`] is enabled.
    pub menu: Option<RowMenu<K>>,
}

pub(super) struct Changes<'frame, K> {
    pub external: Option<&'frame dyn Fn(K) -> bool>,
    pub requests: Vec<Request<K>>,
    pub menu: Option<RowMenu<K>>,
    pub keyboard_menu: bool,
    pub request_focus: bool,
    pub opened: Option<K>,
    pub sort: Option<Sort>,
    pub active: Option<Rect>,
}

impl<'a> Collection<'a> {
    /// Creates a virtual table with a fixed heading row.
    /// Keep the same ID, state and columns across resizes to retain cell focus.
    pub const fn table(id: Id, label: &'a str, columns: &'a [Column<'a>]) -> Self {
        Self {
            kind: Kind::Table,
            columns,
            ..Self::list(id, label)
        }
    }

    /// Creates a single-column virtual list.
    pub const fn list(id: Id, label: &'a str) -> Self {
        Self {
            id,
            kind: Kind::List,
            columns: &[],
            max_height: f32::INFINITY,
            removable: false,
            menu: false,
            cells: false,
            row_name: None,
            selected_description: None,
            decorate: None,
            stripe: RowStyle::Plain,
            label,
        }
    }

    /// Creates a tree for the preorder supplied to [`State::set_tree`].
    pub const fn tree(id: Id, label: &'a str) -> Self {
        Self {
            kind: Kind::Tree,
            ..Self::list(id, label)
        }
    }

    /// Limits logical height, with room for at least one full row.
    pub const fn max_height(mut self, height: f32) -> Self {
        self.max_height = height;
        self
    }

    /// Enables Delete and Backspace requests for selectable rows.
    pub const fn removable(mut self) -> Self {
        self.removable = true;
        self
    }

    /// Enables context menu requests by pointer, keyboard and assistive technology.
    pub const fn with_menu(mut self) -> Self {
        self.menu = true;
        self
    }

    /// Moves table focus between cells with Left and Right while selection stays on rows.
    pub const fn cell_navigation(mut self) -> Self {
        self.cells = matches!(self.kind, Kind::Table);
        self
    }

    /// Supplies a visual caption for visible table cells by row and column.
    /// The original text remains available for search, spoken names and sorting.
    pub const fn decorate(mut self, draw: Decorate<'a>) -> Self {
        self.decorate = Some(draw);
        self
    }

    /// Alternates resting row fills while keeping the shared separators.
    pub const fn striped(mut self) -> Self {
        self.stripe = RowStyle::Striped;
        self
    }

    /// Names each rendered table row from its non-blank cell labels in column order.
    /// The default accessible name is the first cell's text.
    pub const fn with_row_name(mut self, name: &'a dyn Fn(&[&str]) -> String) -> Self {
        if matches!(self.kind, Kind::Table) {
            self.row_name = Some(name);
        }
        self
    }

    /// Adds localised context to selected rows without changing row or cell names.
    pub fn selected_description(mut self, text: &'a str) -> Self {
        self.selected_description = (!text.trim().is_empty()).then_some(text);
        self
    }

    pub(super) fn headings(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.columns
            .iter()
            .enumerate()
            .filter_map(|(i, column)| (self.cells || column.sorted.is_some()).then_some(i))
    }

    const fn role(&self, selection: Selection) -> Role {
        match (self.kind, selection) {
            (Kind::Tree, _) => Role::Tree,
            (Kind::List, Selection::None) => Role::List,
            (Kind::List, _) => Role::ListBox,
            (Kind::Table, Selection::None) => Role::Table,
            (Kind::Table, _) => Role::Grid,
        }
    }

    /// Draws visible records, obtaining text by stable object key and column index.
    /// Type-ahead may query the active column outside the viewport.
    pub fn show<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
        self,
        ui: &mut Ui,
        state: &mut State<K>,
        text: impl FnMut(K, usize) -> T,
    ) -> Outcome<K> {
        IndexedFrame::stored(state).show(ui, self, text)
    }

    /// Draws selection from the host, querying only the rendered rows.
    /// Apply [`Outcome::requests`] after drawing. The view tracks focus and the
    /// range anchor independently of the selection stored in [`State`].
    pub fn show_external<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
        self,
        ui: &mut Ui,
        state: &mut State<K>,
        selected: impl Fn(K) -> bool,
        text: impl FnMut(K, usize) -> T,
    ) -> Outcome<K> {
        IndexedFrame::stored(state).show_external(ui, self, selected, text)
    }

    pub(super) fn render<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
        self,
        ui: &mut Ui,
        frame: &mut IndexedFrame<'_, K>,
        external: Option<&dyn Fn(K) -> bool>,
        mut text: impl FnMut(K, usize) -> T,
    ) -> Outcome<K> {
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_label(self.label)
            .accessibility_role(self.role(frame.state.selection))
            .sense(Sense::focusable_noninteractive())
            .layout(Layout::top_down(egui::Align::Min));
        let available = ui.available_rect_before_wrap();
        let visible = available.intersect(ui.clip_rect()).x_range();
        let group = if self.kind == Kind::Table && visible.span() > 0.0 {
            group.max_rect(Rect::from_x_y_ranges(visible, available.y_range()))
        } else {
            group
        };
        let mut changes = Changes {
            external,
            requests: Vec::new(),
            menu: None,
            keyboard_menu: false,
            request_focus: false,
            opened: None,
            sort: None,
            active: None,
        };
        let response = ui.scope_builder(group, |ui| {
            let layout = Geometry::new(ui, &self, frame.state.rows.depth);
            self.prepare_focus(ui, frame, &layout);
            let previous_heading = frame.state.header;
            keyboard::handle(ui, &self, frame, &mut changes, &mut text);
            let reveal = frame.state.viewport.reveal || previous_heading != frame.state.header;
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut scroll = ScrollArea::horizontal();
            if self.kind == Kind::Table {
                ui.shrink_clip_rect(Rect::from_x_y_ranges(visible, ui.clip_rect().y_range()));
                scroll = scroll.min_scrolled_width(0.0);
            }
            let area = scroll.auto_shrink([false, true]).show(ui, |ui| {
                ui.set_min_width(layout.width + layout.bar);
                if self.kind == Kind::Table {
                    header::draw(ui, &self, frame.state, &mut changes, &layout);
                }
                self.body(ui, frame, &mut changes, &layout, &mut text);
                if (self.cells || frame.state.header.is_some())
                    && reveal
                    && let Some(rect) = changes.active
                    && !ui.clip_rect().contains_rect(rect)
                {
                    ui.scroll_to_rect(rect, None);
                }
            });
            if self.kind == Kind::Table {
                crate::group_bounds(ui, self.id, area.inner_rect);
            }
            ui.ctx().accesskit_node_builder(self.id, |node| {
                node.set_size_of_set(frame.rows().len());
                if self.kind == Kind::Table {
                    node.set_row_count(frame.rows().len());
                    node.set_column_count(self.columns.len().max(1));
                }
                if frame.state.selection == Selection::Multiple {
                    node.set_multiselectable();
                }
            });
            reveal || frame.state.viewport.reveal
        });
        // The composite response can surrender focus to a clicked child as the scope ends.
        if changes.request_focus {
            response.response.request_focus();
            ui.ctx().request_repaint();
        }
        if response.inner
            && let Some(rect) = changes.active
            && !ui.clip_rect().contains_rect(rect)
        {
            ui.scroll_to_rect(rect, None);
        }
        Outcome {
            response: response.response,
            opened: changes.opened,
            sort: changes.sort,
            requests: changes.requests,
            menu: changes.menu,
        }
    }

    fn prepare_focus<K: Copy + Eq + AsIdSalt>(
        &self,
        ui: &Ui,
        frame: &mut IndexedFrame<'_, K>,
        layout: &Geometry,
    ) {
        frame.state.column = if self.cells {
            frame.state.column.min(self.columns.len().saturating_sub(1))
        } else {
            0
        };
        if self.cells && frame.rows().len() == 0 && !self.columns.is_empty() {
            frame.state.resume_cell |=
                frame.state.header.is_none() && frame.state.preferred.is_some();
            frame.state.header = Some(frame.state.column);
        } else if std::mem::take(&mut frame.state.resume_cell)
            || frame
                .state
                .header
                .is_some_and(|index| !self.headings().any(|i| i == index))
        {
            frame.state.header = None;
        }
        if (self.cells || frame.state.header.is_some()) && ui.response().has_focus() {
            frame
                .state
                .viewport
                .follow_resize(ui.available_width(), layout.height, layout.stride);
        }
        if ui.response().gained_focus() {
            frame.state.viewport.reveal = true;
        }
    }

    fn body<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
        &self,
        ui: &mut Ui,
        frame: &mut IndexedFrame<'_, K>,
        changes: &mut Changes<K>,
        layout: &Geometry,
        text: &mut impl FnMut(K, usize) -> T,
    ) {
        let count = frame.rows().len();
        let scroll = frame
            .state
            .viewport
            .area(ui, layout.height, layout.stride, frame.state.index, count)
            .show_viewport(ui, |ui, window| {
                let range = viewport::visible(ui, window, layout.stride, count);
                let mut labels = Vec::new();
                for index in range {
                    let rect = layout.allocate(ui);
                    if let Some(item) = frame.rows().get(index) {
                        row::Row {
                            view: self,
                            layout,
                            item,
                            selected: frame.state.selection != Selection::None
                                && changes.external.map_or_else(
                                    || frame.state.is_selected(item.key),
                                    |selected| selected(item.key),
                                ),
                            index,
                            rect,
                        }
                        .draw(ui, frame, changes, text, &mut labels);
                    }
                }
            });
        frame.state.viewport.record(
            scroll.state.clamped_offset().y,
            scroll.inner_rect.height(),
            layout.stride,
        );
        if frame.index.is_some() {
            let first = frame
                .rows()
                .get(frame.state.viewport.first())
                .map(|row| row.key);
            if let Some(bookmark) = &mut frame.state.bookmark {
                bookmark.first = first;
            }
        }
    }

    pub(super) fn active<K>(&self, ui: &Ui, changes: &mut Changes<K>, response: &Response) {
        ui.ctx().accesskit_node_builder(self.id, |node| {
            node.set_active_descendant(response.id.accesskit_id());
        });
        super::record_active(ui, self.id, response.id);
        if ui.memory(|memory| memory.has_focus(self.id)) {
            super::geometry::focus(ui, response);
        }
        changes.active = Some(response.rect);
    }
}
