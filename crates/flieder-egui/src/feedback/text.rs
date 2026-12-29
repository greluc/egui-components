use egui::{Align, Color32, Frame, Label, Layout, Response, RichText, TextStyle, Ui, vec2};

/// Semantic emphasis on the current surface.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tone {
    /// Ordinary information.
    Normal,
    /// Important information.
    Strong,
    /// Attention required.
    Warning,
    /// Failure.
    Error,
}
impl Tone {
    pub(super) fn ink(self, ui: &Ui) -> Color32 {
        let visuals = ui.visuals();
        match self {
            Self::Normal => visuals.text_color(),
            Self::Strong => visuals.strong_text_color(),
            Self::Warning => visuals.warn_fg_color,
            Self::Error => visuals.error_fg_color,
        }
    }
}

/// Single-line text with an independent, host-sanitised accessible name.
#[must_use]
pub struct Bounded<'a> {
    display: &'a str,
    name: &'a str,
    tone: Tone,
    end: bool,
}
impl<'a> Bounded<'a> {
    /// Supply safe display and spoken strings separately from copy data.
    pub const fn new(display: &'a str, name: &'a str) -> Self {
        Self {
            display,
            name,
            tone: Tone::Normal,
            end: false,
        }
    }
    /// Aligns numbers to the trailing edge.
    pub const fn end(mut self) -> Self {
        self.end = true;
        self
    }
    /// Emphasises the visible value.
    pub const fn highlighted(mut self) -> Self {
        self.tone = Tone::Strong;
        self
    }
    /// Elides the displayed text without shortening its name.
    pub fn show(self, ui: &mut Ui, width: f32) -> Response {
        let layout = if self.end {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let height = ui.text_style_height(&TextStyle::Body);
        let width = width.max(0.0).min(ui.available_width().max(0.0));
        ui.allocate_ui_with_layout(vec2(width, height), layout, |ui| {
            let mut text = RichText::new(self.display).color(self.tone.ink(ui));
            if self.tone == Tone::Strong {
                text = text.strong();
            }
            let label = ui.add(Label::new(text).truncate().selectable(false));
            ui.ctx().accesskit_node_builder(label.id, |node| {
                node.set_label(self.name);
                node.set_value(self.name);
            });
            label
        })
        .inner
    }
}

/// A passive, intrinsically sized status label.
#[derive(Clone, Copy)]
#[must_use]
pub struct Badge<'a> {
    text: &'a str,
    tone: Tone,
}
impl<'a> Badge<'a> {
    /// Leaves the translated count or category intact.
    pub const fn new(text: &'a str, tone: Tone) -> Self {
        Self { text, tone }
    }
    /// Measures the uncropped caption and both insets.
    #[must_use]
    pub fn width(self, ui: &Ui) -> f32 {
        let text = ui.painter().layout_no_wrap(
            self.text.to_owned(),
            TextStyle::Body.resolve(ui.style()),
            self.tone.ink(ui),
        );
        2.0_f32.mul_add(ui.spacing().button_padding.x, text.size().x)
    }
    /// Draws a non-interactive badge bounded by the supplied width.
    pub fn show(self, ui: &mut Ui, width: f32) -> Response {
        let width = self.width(ui).min(width).min(ui.available_width());
        let padding = ui.spacing().button_padding;
        Frame::new()
            .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
            .corner_radius(ui.visuals().widgets.inactive.corner_radius)
            .inner_margin(padding)
            .show(ui, |ui| {
                let mut label = Bounded::new(self.text, self.text);
                label.tone = self.tone;
                label.show(ui, 2.0_f32.mul_add(-padding.x, width))
            })
            .inner
    }
}

/// A status strip where selection and failures take precedence over a path.
#[derive(Clone, Copy)]
#[must_use]
pub struct Strip<'a> {
    context: &'a str,
    selection: &'a str,
    problem: &'a str,
}
impl<'a> Strip<'a> {
    /// Empty zones reserve no space.
    pub const fn new(context: &'a str, selection: &'a str, problem: &'a str) -> Self {
        Self {
            context,
            selection,
            problem,
        }
    }
    /// Lets the priority zones wrap when the current panel is narrow.
    pub fn show(self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            for (text, tone) in [(self.problem, Tone::Error), (self.selection, Tone::Strong)] {
                if !text.is_empty() {
                    ui.label(RichText::new(text).color(tone.ink(ui)));
                }
            }
            if !self.context.is_empty() {
                if ui.available_size_before_wrap().x < ui.spacing().interact_size.x {
                    ui.end_row();
                }
                Bounded::new(self.context, self.context)
                    .show(ui, ui.available_size_before_wrap().x);
            }
        });
    }
}
