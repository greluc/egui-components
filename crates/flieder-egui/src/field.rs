use egui::accesskit::{Invalid, Live};
use egui::{Id, Label, Response, RichText, Stroke, StrokeKind, Ui, UiBuilder, Widget};

use crate::ViewTheme;
use crate::dialog::FormPass;

/// Placement shared by text editors, combo boxes and shortcut buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub enum LabelPosition {
    /// Stack the caption and control.
    #[default]
    Above,
    /// Use the caption's natural width if the preferred editor width fits.
    Beside,
    /// Give the caption a fraction of the available width after spacing.
    /// A share outside (0, 1) or insufficient space puts the caption above.
    Column(f32),
}

impl LabelPosition {
    fn width(self, ui: &Ui, label: &str) -> Option<f32> {
        if matches!(self, Self::Above) || !ui.available_width().is_finite() {
            return None;
        }
        let spacing = ui.spacing();
        let available = ui.available_width() - spacing.item_spacing.x;
        let font = ui
            .style()
            .override_font_id
            .clone()
            .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()));
        let text = ui
            .painter()
            .layout_no_wrap(label.to_owned(), font, ui.visuals().text_color());
        if text.rows.len() > 1 {
            return None;
        }
        let caption = text.size().x;
        match self {
            Self::Above => None,
            Self::Beside => (available >= caption + spacing.text_edit_width).then_some(caption),
            Self::Column(share) => {
                let width = available * share;
                let minimum = spacing.combo_width.max(spacing.interact_size.x);
                (share > 0.0 && share < 1.0 && caption <= width && available - width >= minimum)
                    .then_some(width)
            }
        }
    }
}

/// A visible wrapping label and optional correction for one editable native widget.
/// The widget must return the response of the focusable control.
#[must_use]
pub struct Field<'copy, Control> {
    id: Id,
    label: &'copy str,
    position: LabelPosition,
    framed: bool,
    control: Control,
    hint: Option<&'copy str>,
    error: Option<&'copy str>,
}

impl<'copy, Control: Widget> Field<'copy, Control> {
    /// Borrows a localised label and takes the caller's viewport-unique identity.
    pub const fn new(id: Id, label: &'copy str, control: Control) -> Self {
        Self {
            id,
            label,
            position: LabelPosition::Above,
            framed: false,
            control,
            hint: None,
            error: None,
        }
    }

    pub(crate) const fn native_frame(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Places the caption beside the field when both fit on one line.
    pub const fn side_label(self) -> Self {
        self.label_position(LabelPosition::Beside)
    }

    /// Shares a caption layout with other controls in the same form.
    pub const fn label_position(mut self, position: LabelPosition) -> Self {
        self.position = position;
        self
    }

    /// Adds a visible hint to the editor's accessible description.
    pub const fn with_hint(mut self, hint: Option<&'copy str>) -> Self {
        self.hint = hint;
        self
    }

    /// Attaches a visible, localised correction to an invalid value.
    pub const fn with_error(mut self, error: Option<&'copy str>) -> Self {
        self.error = error;
        self
    }
}

impl ViewTheme {
    pub(crate) fn paint_hint<'copy>(
        ui: &mut Ui,
        response: &Response,
        hint: Option<&'copy str>,
    ) -> Option<&'copy str> {
        let message = hint.filter(|copy| !copy.trim().is_empty())?;
        ui.add(Label::new(RichText::new(message).small().weak()).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_description(message);
        });
        Some(message)
    }
}

impl<Control: Widget> Widget for Field<'_, Control> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show_validated(ui, |ui, control| (ui.add(control), None))
    }
}

impl<Control: Widget> Field<'_, Control> {
    /// Associates any correction produced by the current edit with its native response.
    pub(crate) fn show_validated(
        self,
        ui: &mut Ui,
        render: impl FnOnce(&mut Ui, Control) -> (Response, Option<String>),
    ) -> Response {
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            let width = self.position.width(ui, self.label);
            let draw = |ui: &mut Ui| {
                let label = Label::new(self.label).wrap();
                let caption =
                    if let (LabelPosition::Column(_), Some(width)) = (self.position, width) {
                        ui.horizontal(|ui| {
                            ui.set_width(width);
                            ui.add(label)
                        })
                        .inner
                    } else {
                        ui.add(label)
                    };
                let (response, correction) = render(ui, self.control);
                (response.labelled_by(caption.id), correction)
            };
            let (response, validation) = match self.position {
                LabelPosition::Above => draw(ui),
                LabelPosition::Column(_) | LabelPosition::Beside if width.is_some() => {
                    ui.horizontal(draw).inner
                }
                LabelPosition::Column(_) | LabelPosition::Beside => ui.vertical(draw).inner,
            };
            ViewTheme::paint_input(ui, &response, self.framed);
            let hint = ViewTheme::paint_hint(ui, &response, self.hint);
            let error = validation.as_deref().or(self.error);
            if let Some(message) = error.filter(|copy| !copy.trim().is_empty()) {
                correction(ui, &response, hint, message);
            }
            FormPass::register(ui, &response, error);
            reveal(ui, &response, error);
            response
        })
        .inner
    }
}

fn reveal(ui: &Ui, response: &Response, error: Option<&str>) {
    if !response.has_focus() {
        return;
    }
    let ring = ViewTheme::focus_rect(response);
    let bounds = ring.union(ui.min_rect());
    let visible = ui.clip_rect();
    let state = (bounds.size(), visible.size(), response.id.with(error));
    let changed = ui.data_mut(|data| {
        let id = response.id.with("field_geometry");
        let previous = data.get_temp(id);
        data.insert_temp(id, state);
        previous != Some(state)
    });
    if (response.gained_focus() || changed) && !visible.contains_rect(bounds) {
        let mut target = bounds;
        if bounds.height() > visible.height() {
            // Anchor the editor once so a longer correction remains freely scrollable.
            target.min.y = ring.top();
            let available = ui.spacing().item_spacing.y.mul_add(-2.0, visible.height());
            target.max.y = target.max.y.min(ring.top() + available.max(ring.height()));
        }
        ui.scroll_to_rect(target, None);
    }
}

fn correction(ui: &mut Ui, response: &Response, hint: Option<&str>, message: &str) {
    let ink = ui.visuals().error_fg_color;
    let radius = ui.visuals().widgets.inactive.corner_radius;
    ui.painter().rect_stroke(
        response.rect,
        radius,
        Stroke::new(2.0, ink),
        StrokeKind::Inside,
    );
    let text = RichText::new(message).color(ink);
    let warning = if let Some(marker) = ViewTheme::error_marker(ui) {
        ViewTheme::error_message(ui, marker, text)
    } else {
        ui.horizontal_top(|ui| {
            ui.label(RichText::new("!").strong().color(ink));
            ui.add(Label::new(text).wrap())
        })
        .inner
    };
    ui.ctx()
        .accesskit_node_builder(warning.id, |node| node.set_live(Live::Polite));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_invalid(Invalid::True);
        node.set_error_message(warning.id.accesskit_id());
        if let Some(hint) = hint {
            node.set_description(format!("{hint}\n{message}"));
        } else {
            node.set_description(message);
        }
    });
}
