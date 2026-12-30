use super::{Column, column};
use egui::{Context, Id, Label, RichText, ScrollArea, TextStyle, Ui};

/// Structural mark that has a visible prefix even without colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Inserted text.
    Added,
    /// Removed text.
    Removed,
    /// Search match.
    Match,
}

/// One visible line with a host-formatted gutter and sanitised selectable text.
#[derive(Clone, Debug)]
#[must_use]
pub struct Line<'a> {
    gutter: String,
    text: &'a str,
    mark: Option<(Mark, &'a str)>,
}
impl<'a> Line<'a> {
    /// Supply a line number, address or an empty gutter.
    pub fn new(gutter: impl Into<String>, text: &'a str) -> Self {
        Self {
            gutter: gutter.into(),
            text,
            mark: None,
        }
    }
    /// Includes the translated meaning alongside the visible prefix.
    pub const fn marked(mut self, mark: Mark, name: &'a str) -> Self {
        self.mark = Some((mark, name));
        self
    }
    fn draw(self, ui: &mut Ui, width: f32) -> egui::Response {
        let height = ui.text_style_height(&TextStyle::Monospace);
        ui.horizontal(|ui| {
            ui.set_min_height(height);
            ui.add_sized(
                [width, height],
                Label::new(RichText::new(self.gutter).monospace())
                    .truncate()
                    .selectable(false),
            );
            if let Some((kind, label)) = self.mark {
                let (prefix, colour) = match kind {
                    Mark::Added => ("+", ui.visuals().strong_text_color()),
                    Mark::Removed => ("-", ui.visuals().error_fg_color),
                    Mark::Match => (">", ui.visuals().warn_fg_color),
                };
                let sign = ui.label(RichText::new(prefix).color(colour).monospace());
                ui.ctx()
                    .accesskit_node_builder(sign.id, |node| node.set_label(label));
            }
            ui.add(
                Label::new(RichText::new(self.text).monospace())
                    .extend()
                    .selectable(true),
            )
        })
        .inner
    }
}

/// A shared vertical index with independently scrollable horizontal lanes.
#[derive(Clone, Copy)]
#[must_use]
pub struct Lines {
    id: Id,
    count: usize,
    lanes: usize,
    gutter: Option<f32>,
    offsets: [Option<f32>; 2],
}
impl Lines {
    /// Uses zero-based indices for visible rows.
    pub const fn new(id: Id, count: usize) -> Self {
        Self {
            id,
            count,
            lanes: 1,
            gutter: None,
            offsets: [None; 2],
        }
    }
    /// Reserves two aligned lanes. Missing lines keep their vertical slot.
    pub const fn paired(mut self) -> Self {
        self.lanes = 2;
        self
    }
    /// Sets the width of the address column in points.
    pub const fn gutter(mut self, width: f32) -> Self {
        self.gutter = Some(width);
        self
    }
    /// Requests text only for the current viewport.
    pub fn show<'a>(
        self,
        ui: &mut Ui,
        jump: Option<usize>,
        source: impl FnMut(usize, usize) -> Option<Line<'a>>,
    ) {
        self.show_with(ui, jump, source, |_, _, _| {});
    }
    /// Supplies each text response for host-defined source menus and selection.
    pub fn show_with<'a>(
        self,
        ui: &mut Ui,
        jump: Option<usize>,
        source: impl FnMut(usize, usize) -> Option<Line<'a>>,
        inspect: impl FnMut(usize, usize, egui::Response),
    ) {
        self.show_named(ui, jump, &[], source, inspect);
    }

    /// Requests a horizontal jump in one lane for this pass.
    /// Non-finite offsets and unavailable lanes are ignored.
    pub fn horizontal_offset(mut self, side: usize, offset: f32) -> Self {
        if let Some(target) = self.offsets.get_mut(side)
            && offset.is_finite()
        {
            *target = Some(offset.max(0.0));
        }
        self
    }

    /// Retrieves the last measured state for this lane after drawing.
    #[must_use]
    pub fn column(self, ctx: &Context, side: usize) -> Option<Column> {
        if side >= self.lanes {
            return None;
        }
        ctx.data(|data| data.get_temp(self.id.with(side)))
    }

    /// Supplies localised accessible names in lane order, starting at zero.
    pub fn show_named<'a>(
        self,
        ui: &mut Ui,
        jump: Option<usize>,
        names: &[&str],
        mut source: impl FnMut(usize, usize) -> Option<Line<'a>>,
        mut inspect: impl FnMut(usize, usize, egui::Response),
    ) {
        let height = ui
            .text_style_height(&TextStyle::Monospace)
            .max(ui.spacing().interact_size.y);
        let gutter = self.gutter.unwrap_or(height * 4.0);
        let mut scroll = ScrollArea::vertical().id_salt(self.id);
        if let Some(index) = jump.filter(|&i| i < self.count) {
            #[expect(
                clippy::cast_precision_loss,
                reason = "Scroll offsets use logical points"
            )]
            let offset = (height + ui.spacing().item_spacing.y) * index as f32;
            scroll = scroll.vertical_scroll_offset(offset);
        }
        scroll.show_rows(ui, height, self.count, |ui, rows| {
            ui.columns(self.lanes, |cols| {
                for (side, lane) in cols.iter_mut().enumerate() {
                    let offset = self.offsets.get(side).copied().flatten();
                    column::show(
                        lane,
                        self.id.with(side),
                        names.get(side).copied(),
                        offset,
                        |ui| {
                            for index in rows.clone() {
                                ui.push_id(self.id.with((side, index)), |ui| {
                                    ui.set_min_height(height);
                                    if let Some(line) = source(index, side) {
                                        inspect(index, side, line.draw(ui, gutter));
                                    }
                                });
                            }
                        },
                    );
                }
            });
        });
    }
}
