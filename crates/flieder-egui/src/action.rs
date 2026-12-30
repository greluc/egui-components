use egui::accesskit::Live;
use egui::epaint::RectShape;
use egui::{
    Button, Color32, Frame, Id, Margin, Response, RichText, Shape, Stroke, StrokeKind,
    TextWrapMode, Ui, UiBuilder, Vec2, Widget,
};
use flieder_design::{ControlColours, ControlRole, Palette};

use crate::segmented::PreviewState;
use crate::{ControlLayout, ViewTheme, appearance};

enum Kind {
    Standard,
    Flat,
    Link,
    QuietDestructive,
    Destructive,
    Toolbar,
    Toggle(bool),
    Primary { fill: Color32, ink: Color32 },
}

/// A wrapping, keyboard-operable action with a stable caller-owned identity.
/// Supply a unique ID per control across the viewport, independent of text and position.
#[must_use]
pub struct Action<'label> {
    id: Id,
    label: &'label str,
    name: Option<&'label str>,
    shortcut: Option<&'label str>,
    polite: bool,
    kind: Kind,
}

impl<'label> Action<'label> {
    /// Creates a standard command button.
    pub const fn new(id: Id, label: &'label str) -> Self {
        Self {
            id,
            label,
            name: None,
            shortcut: None,
            polite: false,
            kind: Kind::Standard,
        }
    }

    /// Supplies the full localised name for a shortened or line-broken caption.
    pub const fn accessible_name(mut self, name: &'label str) -> Self {
        self.name = Some(name);
        self
    }

    /// Announces the host's localised shortcut without consuming any key.
    pub const fn shortcut(mut self, caption: &'label str) -> Self {
        self.shortcut = Some(caption);
        self
    }

    /// Requests polite announcements when this button changes.
    pub const fn polite(mut self) -> Self {
        self.polite = true;
        self
    }

    /// Marks an irreversible command whose visible verb names its consequence.
    pub const fn destructive(id: Id, label: &'label str) -> Self {
        Self {
            kind: Kind::Destructive,
            ..Self::new(id, label)
        }
    }

    /// Returns activation of a labelled text link without opening a location.
    pub const fn link(id: Id, label: &'label str) -> Self {
        Self {
            kind: Kind::Link,
            ..Self::new(id, label)
        }
    }

    /// Uses an unframed command for low-emphasis actions.
    pub const fn flat(id: Id, label: &'label str) -> Self {
        Self {
            kind: Kind::Flat,
            ..Self::new(id, label)
        }
    }

    /// Uses the error ink without a permanent destructive frame.
    pub const fn quiet_destructive(id: Id, label: &'label str) -> Self {
        Self {
            kind: Kind::QuietDestructive,
            ..Self::new(id, label)
        }
    }

    fn layout(&self, ui: &Ui) -> ControlLayout {
        let role = if matches!(self.kind, Kind::Toolbar) {
            ControlRole::Toolbar
        } else {
            ControlRole::Action
        };
        let mut layout = ControlLayout::new(ui, role);
        if let Some(stroke) = self.outline(ui, ViewTheme::controls(ui.stack()))
            && ViewTheme::metrics(ui.stack(), role).is_none()
        {
            // Reserve the explicit border against the resting frame in every interaction state.
            let rest = ViewTheme::resting_visuals(ui);
            let frame = Frame::new()
                .inner_margin(Margin::from(layout.padding))
                .apply_stroke_and_expansion_without_layout_shift(rest.bg_stroke, rest.expansion)
                .stroke(stroke);
            layout.padding = Margin::from(frame.total_margin()).left_top();
        }
        layout
    }

    /// Measures the natural single-line target including padding and minimum size.
    #[must_use]
    pub fn width(&self, ui: &Ui) -> f32 {
        self.size(ui, f32::INFINITY).x
    }

    pub(crate) fn size(&self, ui: &Ui, width: f32) -> Vec2 {
        self.layout(ui).label_size(ui, self.label, width)
    }

    /// Creates a shorter command for toolbars and table rows with a full hit area.
    pub const fn toolbar(id: Id, label: &'label str) -> Self {
        Self {
            kind: Kind::Toolbar,
            ..Self::new(id, label)
        }
    }

    /// Exposes the current toggle state to assistive technology without mutating it.
    pub const fn toggle(id: Id, label: &'label str, selected: bool) -> Self {
        Self {
            kind: Kind::Toggle(selected),
            ..Self::new(id, label)
        }
    }

    /// Pairs the resolved accent fill with its contrasting label.
    pub const fn primary(id: Id, label: &'label str, palette: &Palette) -> Self {
        Self {
            kind: Kind::Primary {
                fill: appearance::colour(palette.accent_fill),
                ink: appearance::colour(palette.on_accent),
            },
            ..Self::new(id, label)
        }
    }

    fn button(&self, ui: &Ui, controls: Option<ControlColours>) -> (Button<'label>, Color32) {
        let visuals = ui.visuals();
        let normal = visuals.widgets.inactive.text_color();
        match self.kind {
            Kind::Link => {
                let ink = visuals.hyperlink_color;
                (
                    Button::new(RichText::new(self.label).color(ink).underline())
                        .frame_when_inactive(false),
                    ink,
                )
            }
            Kind::Flat => (Button::new(self.label).frame_when_inactive(false), normal),
            Kind::QuietDestructive => {
                let ink = visuals.error_fg_color;
                (
                    Button::new(RichText::new(self.label).color(ink)).frame_when_inactive(false),
                    ink,
                )
            }
            Kind::Standard | Kind::Toolbar => (
                Button::new(self.label).frame_when_inactive(visuals.button_frame),
                normal,
            ),
            Kind::Destructive => {
                let ink = visuals.error_fg_color;
                let button = Button::new(RichText::new(self.label).color(ink))
                    .fill(ViewTheme::resting_visuals(ui).weak_bg_fill);
                (button, ink)
            }
            Kind::Toggle(selected) => {
                let (button, ink) = match (selected, controls) {
                    (true, Some(pack)) => {
                        let ink = appearance::colour(pack.selection.ink);
                        let button = Button::new(RichText::new(self.label).color(ink))
                            .fill(appearance::colour(pack.selection.fill));
                        (button, ink)
                    }
                    (true, None) => (Button::new(self.label), visuals.selection.stroke.color),
                    (false, _) => (Button::new(self.label), normal),
                };
                let button = button
                    .selected(selected)
                    .frame(true)
                    .frame_when_inactive(selected || visuals.button_frame);
                (button, ink)
            }
            Kind::Primary { fill, ink } => {
                let button = Button::new(RichText::new(self.label).color(ink)).fill(fill);
                (button, ink)
            }
        }
    }

    fn outline(&self, ui: &Ui, controls: Option<ControlColours>) -> Option<Stroke> {
        Some(match self.kind {
            Kind::Destructive => Stroke::new(2.0, ui.visuals().error_fg_color),
            Kind::Primary { .. } => {
                let mut edge = ui.visuals().widgets.active.bg_stroke;
                if let Some(pack) = controls {
                    edge.color = appearance::colour(pack.edge);
                }
                edge
            }
            Kind::Standard
            | Kind::Flat
            | Kind::Link
            | Kind::QuietDestructive
            | Kind::Toolbar
            | Kind::Toggle(_) => return None,
        })
    }

    pub(crate) fn pick<Choice: Copy + Eq>(
        ui: &mut Ui,
        selection: &mut Choice,
        choices: impl IntoIterator<Item = Choice>,
        button: impl Fn(Choice, bool) -> Self,
    ) {
        // Every button in this frame must describe the same selection to AccessKit.
        let current = *selection;
        ui.horizontal_wrapped(|ui| {
            for choice in choices {
                if ui.add(button(choice, choice == current)).clicked() {
                    *selection = choice;
                }
            }
        });
    }
}

impl Action<'_> {
    fn show(&self, ui: &mut Ui, layout: &ControlLayout, wrap: TextWrapMode) -> Response {
        ui.style_mut().override_font_id = Some(layout.font.clone());
        ui.spacing_mut().button_padding = layout.padding;
        let controls = ViewTheme::controls(ui.stack());
        let (button, ink) = self.button(ui, controls);
        let button = button.frame(true).wrap_mode(wrap).min_size(layout.minimum);
        let response =
            if matches!(self.kind, Kind::Toolbar) && layout.size.visual < layout.size.target {
                let background = ui.painter().add(Shape::Noop);
                let response = stroked_button(ui, button.fill(Color32::TRANSPARENT), Stroke::NONE);
                let visuals = ui.style().interact(&response);
                let frame = RectShape::new(
                    layout.surface(response.rect),
                    visuals.corner_radius,
                    visuals.weak_bg_fill,
                    visuals.bg_stroke,
                    StrokeKind::Inside,
                );
                ui.painter().set(background, frame);
                response
            } else if let Some(stroke) = self.outline(ui, controls) {
                stroked_button(ui, button, stroke)
            } else {
                ui.add(button)
            };
        self.announce(ui, &response);
        self.decorate(ui, &response, ink, controls);
        response
    }

    fn announce(&self, ui: &Ui, response: &Response) {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            if let Some(name) = self.name.filter(|name| !name.trim().is_empty()) {
                node.set_label(name);
            }
            if matches!(self.kind, Kind::Link) {
                node.set_role(egui::accesskit::Role::Link);
            }
            if self.polite {
                node.set_live(Live::Polite);
            }
            if let Some(shortcut) = self.shortcut {
                node.set_keyboard_shortcut(shortcut);
            }
        });
    }

    fn decorate(
        &self,
        ui: &Ui,
        response: &Response,
        ink: Color32,
        controls: Option<ControlColours>,
    ) {
        let sample = ViewTheme::preview_state(ui);
        let down = sample.map_or_else(
            || response.is_pointer_button_down_on(),
            |state| state == PreviewState::Pressed,
        );
        let hover = sample.map_or_else(
            || response.hovered(),
            |state| state == PreviewState::Hovered,
        );
        if matches!(self.kind, Kind::Toggle(true)) {
            let edge = response.rect.shrink(4.0);
            ui.painter().line_segment(
                [edge.left_bottom(), edge.right_bottom()],
                Stroke::new(2.0, ink),
            );
        }
        if matches!(self.kind, Kind::Primary { .. } | Kind::Destructive) && (hover || down) {
            ui.painter().rect_stroke(
                response.rect.shrink(2.0),
                ui.visuals().widgets.active.corner_radius,
                Stroke::new(if down { 2.0 } else { 1.0 }, ink),
                StrokeKind::Inside,
            );
        }
        if ViewTheme::unavailable(ui) {
            let edge = response.rect.shrink(4.0);
            ui.painter().extend(Shape::dashed_line(
                &[edge.left_top(), edge.right_top()],
                Stroke::new(1.0, ink),
                4.0,
                3.0,
            ));
        }
        if sample.map_or_else(
            || response.has_focus(),
            |state| state == PreviewState::Focused,
        ) {
            ViewTheme::paint_focus(ui, response, controls.map(|pack| pack.focus));
        }
    }
}

// The frame must know the stroke before egui resolves its internal padding.
fn stroked_button(ui: &mut Ui, button: Button<'_>, stroke: Stroke) -> Response {
    let widgets = &mut ui.visuals_mut().widgets;
    let original = [
        widgets.inactive.bg_stroke,
        widgets.hovered.bg_stroke,
        widgets.active.bg_stroke,
    ];
    [
        widgets.inactive.bg_stroke,
        widgets.hovered.bg_stroke,
        widgets.active.bg_stroke,
    ] = [stroke; 3];
    let response = ui.add(button);
    let widgets = &mut ui.visuals_mut().widgets;
    [
        widgets.inactive.bg_stroke,
        widgets.hovered.bg_stroke,
        widgets.active.bg_stroke,
    ] = original;
    response
}

impl Widget for Action<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let layout = self.layout(ui);
        let width = layout.label_size(ui, self.label, f32::INFINITY).x;
        if ui.layout().is_horizontal() && ui.layout().main_wrap() {
            let remaining = ui.available_size_before_wrap().x;
            if remaining < ui.available_width() && remaining < width {
                ui.end_row();
            }
        }
        let wrap = if width <= ui.available_width() {
            TextWrapMode::Extend
        } else {
            TextWrapMode::Wrap
        };
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            self.show(ui, &layout, wrap)
        })
        .inner
    }
}
