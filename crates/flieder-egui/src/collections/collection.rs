use egui::accesskit::Role;
use egui::{AsIdSalt, Id, Layout, Rect, Response, ScrollArea, Sense, Ui, UiBuilder};

use super::geometry::Geometry;
use super::{Column, Selection, Sort, State, header, keyboard, row};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Kind {
    Table,
    List,
    Tree,
}

/// A named virtual view with one keyboard focus stop.
#[must_use]
pub struct Collection<'a> {
    pub(super) id: Id,
    pub(super) kind: Kind,
    pub(super) columns: &'a [Column<'a>],
    pub(super) max_height: f32,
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
}

pub(super) struct Changes<K> {
    pub opened: Option<K>,
    pub sort: Option<Sort>,
    pub active: Option<Rect>,
}

impl<'a> Collection<'a> {
    /// Creates a virtual table with a fixed heading row.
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

    pub(super) fn sortable(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.columns
            .iter()
            .enumerate()
            .filter_map(|(i, column)| column.sorted.map(|_| i))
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
    /// Type-ahead may also query column zero outside the viewport.
    pub fn show<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
        self,
        ui: &mut Ui,
        state: &mut State<K>,
        mut text: impl FnMut(K, usize) -> T,
    ) -> Outcome<K> {
        let group = UiBuilder::new()
            .scope_id(self.id)
            .accessibility_label(self.label)
            .accessibility_role(self.role(state.selection))
            .sense(Sense::focusable_noninteractive())
            .layout(Layout::top_down(egui::Align::Min));
        let mut changes = Changes {
            opened: None,
            sort: None,
            active: None,
        };
        let response = ui.scope_builder(group, |ui| {
            let layout = Geometry::new(ui, &self, state.rows.depth);
            if state
                .header
                .is_some_and(|index| !self.sortable().any(|i| i == index))
            {
                state.header = None;
            }
            if ui.response().gained_focus() {
                state.viewport.reveal = true;
            }
            keyboard::handle(ui, &self, state, &mut changes, &mut text);
            let reveal = state.viewport.reveal;
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::horizontal()
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.set_min_width(layout.width + layout.bar);
                    if self.kind == Kind::Table {
                        header::draw(ui, &self, state, &mut changes, &layout);
                    }
                    self.body(ui, state, &mut changes, &layout, &mut text);
                });
            ui.ctx().accesskit_node_builder(self.id, |node| {
                node.set_size_of_set(state.rows.len());
                if self.kind == Kind::Table {
                    node.set_row_count(state.rows.len());
                    node.set_column_count(self.columns.len().max(1));
                }
                if state.selection == Selection::Multiple {
                    node.set_multiselectable();
                }
            });
            reveal || state.viewport.reveal
        });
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
        }
    }

    fn body<K: Copy + Eq + AsIdSalt, T: AsRef<str>>(
        &self,
        ui: &mut Ui,
        state: &mut State<K>,
        changes: &mut Changes<K>,
        layout: &Geometry,
        text: &mut impl FnMut(K, usize) -> T,
    ) {
        let count = state.rows.len();
        let scroll = state
            .viewport
            .area(ui, layout.height, layout.stride, state.index, count)
            .show_rows(ui, layout.stride, count, |ui, range| {
                for index in range {
                    let rect = layout.allocate(ui);
                    if let Some(item) = state.rows.get(index) {
                        row::Row {
                            view: self,
                            layout,
                            item,
                            index,
                            rect,
                        }
                        .draw(ui, state, changes, text);
                    }
                }
            });
        state.viewport.record(
            scroll.state.clamped_offset().y,
            scroll.inner_rect.height(),
            layout.stride,
        );
    }

    pub(super) fn active<K>(&self, ui: &Ui, changes: &mut Changes<K>, response: &Response) {
        ui.ctx().accesskit_node_builder(self.id, |node| {
            node.set_active_descendant(response.id.accesskit_id());
        });
        if ui.memory(|memory| memory.has_focus(self.id)) {
            super::geometry::focus(ui, response);
        }
        changes.active = Some(response.rect);
    }
}
