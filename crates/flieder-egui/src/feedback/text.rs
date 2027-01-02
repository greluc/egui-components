use egui::{Align, Color32, Frame, Label, Layout, Response, RichText, TextStyle, Ui, vec2};

use flieder_design::{ErrorMarker, metrics};

use crate::{ViewTheme, appearance};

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
        let ink = self.tone.ink(ui);
        self.show_ink(ui, width, ink)
    }

    fn show_ink(self, ui: &mut Ui, width: f32, ink: Color32) -> Response {
        let layout = if self.end {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let height = ui.text_style_height(&TextStyle::Body);
        let width = width.max(0.0).min(ui.available_width().max(0.0));
        ui.allocate_ui_with_layout(vec2(width, height), layout, |ui| {
            let mut text = RichText::new(self.display).color(ink);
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
    /// Measures the uncropped caption, optional marker, padding and frame.
    #[must_use]
    pub fn width(self, ui: &Ui) -> f32 {
        self.layout(ui).width
    }

    fn layout(self, ui: &Ui) -> BadgeLayout {
        let marker = if self.tone == Tone::Error {
            ViewTheme::error_marker(ui)
        } else {
            None
        };
        let frame = Frame::new().inner_margin(ui.spacing().button_padding);
        let frame = marker.map_or_else(
            || {
                frame
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .corner_radius(ui.visuals().widgets.inactive.corner_radius)
            },
            |pair| {
                frame
                    .corner_radius(metrics::CONTROL_RADIUS)
                    .fill(appearance::colour(pair.fill))
            },
        );
        let text = ui.painter().layout_no_wrap(
            self.text.to_owned(),
            TextStyle::Body.resolve(ui.style()),
            self.tone.ink(ui),
        );
        let prefix = marker.map_or(0.0, |_| Self::marker_width(ui));
        let width = text.size().x + prefix + frame.total_margin().sum().x;
        BadgeLayout {
            frame,
            marker,
            width,
        }
    }

    /// Draws a non-interactive badge bounded by the supplied width.
    pub fn show(self, ui: &mut Ui, width: f32) -> Response {
        let layout = self.layout(ui);
        let width = layout.width.min(width).min(ui.available_width()).max(0.0);
        let space = (width - layout.frame.total_margin().sum().x).max(0.0);
        layout
            .frame
            .show(ui, |ui| {
                let mut label = Bounded::new(self.text, self.text);
                label.tone = self.tone;
                if let Some(marker) = layout.marker {
                    let ink = appearance::colour(marker.ink);
                    let prefix = Self::marker_width(ui);
                    if space > prefix {
                        return ui
                            .horizontal_top(|ui| {
                                Self::symbol(ui, ink);
                                label.show_ink(ui, space - prefix, ink)
                            })
                            .inner;
                    }
                    return label.show_ink(ui, space, ink);
                }
                label.show(ui, space)
            })
            .inner
    }
}

struct BadgeLayout {
    frame: Frame,
    marker: Option<ErrorMarker>,
    width: f32,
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
                    let text = RichText::new(text).color(tone.ink(ui));
                    if tone == Tone::Error
                        && let Some(marker) = ViewTheme::error_marker(ui)
                    {
                        ViewTheme::error_message(ui, marker, text);
                    } else {
                        ui.label(text);
                    }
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
