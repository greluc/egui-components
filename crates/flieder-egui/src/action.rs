use egui::accesskit::{Live, Role, TextDirection};
use egui::epaint::RectShape;
use egui::{
    Button, Color32, Frame, Id, Margin, Response, RichText, Shape, Stroke, StrokeKind,
    TextWrapMode, Ui, UiBuilder, Vec2, Widget,
};
use flieder_design::{ControlColours, ControlRole, Palette};

use crate::segmented::PreviewState;
use crate::{ControlLayout, ViewTheme, appearance, typography};

enum Kind {
    Standard,
    Flat,
    Link,
    QuietDestructive,
    Destructive,
    Toolbar,
    Toggle(bool),
    Primary(Palette),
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
    default_button: bool,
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
            default_button: false,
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

    /// Announces a host-selected default command without changing its paint or handling Enter.
    pub const fn default_button(mut self) -> Self {
        self.default_button = true;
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
        if matches!(self.kind, Kind::Primary(_)) && ui.style().override_font_id.is_none() {
            layout.font.family = typography::semibold(ui.style()).family;
        }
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
            kind: Kind::Primary(*palette),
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
                    Self::caption(RichText::new(self.label).color(ink).underline())
                        .frame_when_inactive(false),
                    ink,
                )
            }
            Kind::Flat => (Self::caption(self.label).frame_when_inactive(false), normal),
            Kind::QuietDestructive => {
                let ink = visuals.error_fg_color;
                (
                    Self::caption(RichText::new(self.label).color(ink)).frame_when_inactive(false),
                    ink,
                )
            }
            Kind::Standard | Kind::Toolbar => (
                Self::caption(self.label).frame_when_inactive(visuals.button_frame),
                normal,
            ),
            Kind::Destructive => {
                let ink = visuals.error_fg_color;
                let button = Self::caption(RichText::new(self.label).color(ink))
                    .fill(ViewTheme::resting_visuals(ui).weak_bg_fill);
                (button, ink)
            }
            Kind::Toggle(selected) => {
                let (button, ink) = match (selected, controls) {
                    (true, Some(pack)) => {
                        let ink = appearance::colour(pack.selection.ink);
                        let button = Self::caption(RichText::new(self.label).color(ink))
                            .fill(appearance::colour(pack.selection.fill));
                        (button, ink)
                    }
                    (true, None) => {
                        let ink = visuals.selection.stroke.color;
                        (Self::caption(RichText::new(self.label).color(ink)), ink)
                    }
                    (false, _) => (Self::caption(self.label), normal),
                };
                let button = button
                    .selected(selected)
                    .frame(true)
                    .frame_when_inactive(selected || visuals.button_frame);
                (button, ink)
            }
            Kind::Primary(palette) => {
                let ink = if ViewTheme::unavailable(ui) {
                    visuals.weak_text_color()
                } else {
                    appearance::colour(palette.on_accent)
                };
                (
                    Self::caption(RichText::new(self.label).color(ink)).fill(Color32::TRANSPARENT),
                    ink,
                )
            }
        }
    }

    fn outline(&self, ui: &Ui, controls: Option<ControlColours>) -> Option<Stroke> {
        Some(match self.kind {
            Kind::Destructive => Stroke::new(2.0, ui.visuals().error_fg_color),
            Kind::Primary(palette) => primary_edge(ui, &palette, controls),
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
            } else if let Kind::Primary(palette) = self.kind {
                let background = ui.painter().add(Shape::Noop);
                let mut spacing = primary_edge(ui, &palette, controls);
                spacing.color = Color32::TRANSPARENT;
                let response = stroked_button(ui, button, spacing);
                let (fill, _, stroke) = primary_state(ui, &response, &palette);
                ui.painter().set(
                    background,
                    RectShape::new(
                        response.rect,
                        ui.visuals().widgets.inactive.corner_radius,
                        fill,
                        stroke,
                        StrokeKind::Inside,
                    ),
                );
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
            let name = self
                .name
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(self.label);
            node.set_label(name);
            if unicode_bidi::get_base_direction(name) == unicode_bidi::Direction::Rtl {
                node.set_text_direction(TextDirection::RightToLeft);
            }
            if matches!(self.kind, Kind::Link) {
                node.set_role(Role::Link);
            } else if self.default_button && !matches!(self.kind, Kind::Toggle(_)) {
                node.set_role(Role::DefaultButton);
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
        if matches!(self.kind, Kind::Toggle(true)) {
            let edge = response.rect.shrink(4.0);
            ui.painter().line_segment(
                [edge.left_bottom(), edge.right_bottom()],
                Stroke::new(2.0, ink),
            );
        }
        if matches!(self.kind, Kind::Destructive) {
            feedback(ui, response, ink, None);
        } else if let Kind::Primary(palette) = &self.kind {
            feedback(ui, response, ink, Some(palette));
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

fn primary_edge(ui: &Ui, palette: &Palette, controls: Option<ControlColours>) -> Stroke {
    let v = ui.visuals();
    let mut edge = v.widgets.active.bg_stroke;
    if let Some(pack) = controls {
        edge.color = appearance::colour(pack.edge);
    } else if edge.color == appearance::colour(palette.accent) {
        edge = Stroke::new(
            v.window_stroke.width,
            appearance::colour(palette.workspace().primary_edge),
        );
    }
    edge
}

impl Action<'_> {
    pub(crate) fn paint_toolbar_primary(ui: &Ui, response: &Response) -> Color32 {
        let palette = ViewTheme::palette_for(ui);
        let v = ui.visuals();
        let fallback = (
            v.selection.bg_fill,
            v.selection.stroke.color,
            v.widgets.active.bg_stroke,
        );
        let (fill, ink, stroke) = palette
            .as_ref()
            .map_or(fallback, |p| primary_state(ui, response, p));
        ui.painter().rect(
            response.rect,
            v.widgets.inactive.corner_radius,
            fill,
            stroke,
            StrokeKind::Inside,
        );
        feedback(ui, response, ink, palette.as_ref());
        ink
    }
}

fn feedback(ui: &Ui, response: &Response, ink: Color32, palette: Option<&Palette>) {
    if ViewTheme::unavailable(ui)
        || palette.is_some_and(|p| p.workspace().primary_hover != p.accent_fill)
    {
        return;
    }
    let (hover, pressed) = pointer_state(ui, response);
    if hover || pressed {
        ui.painter().rect_stroke(
            response.rect.shrink(2.0),
            ui.visuals().widgets.active.corner_radius,
            Stroke::new(if pressed { 2.0 } else { 1.0 }, ink),
            StrokeKind::Inside,
        );
    }
}

fn pointer_state(ui: &Ui, response: &Response) -> (bool, bool) {
    if let Some(state) = ViewTheme::preview_state(ui) {
        return (
            state == PreviewState::Hovered,
            state == PreviewState::Pressed,
        );
    }
    (response.hovered(), response.is_pointer_button_down_on())
}

fn primary_state(ui: &Ui, response: &Response, p: &Palette) -> (Color32, Color32, Stroke) {
    if ViewTheme::unavailable(ui) {
        return (
            appearance::colour(p.control),
            ui.visuals().weak_text_color(),
            Stroke::new(
                ui.visuals().window_stroke.width,
                appearance::colour(p.border),
            ),
        );
    }
    let (hover, pressed) = pointer_state(ui, response);
    let amount = if ViewTheme::preview_state(ui).is_some() || ui.style().animation_time <= 0.0 {
        f32::from(hover)
    } else {
        ui.ctx().animate_bool_with_time(
            response.id.with("flieder.primary"),
            hover,
            ui.style().animation_time,
        )
    };
    let w = p.workspace();
    let controls = ViewTheme::controls(ui.stack());
    let mut edge = primary_edge(ui, p, controls);
    if controls.is_none() && w.primary_hover != p.accent_fill {
        edge.color = edge.color.lerp_to_gamma(
            appearance::colour(w.primary_hover_edge),
            if pressed { 1.0 } else { amount },
        );
    }
    let fill = if pressed {
        appearance::colour(w.primary_pressed)
    } else {
        appearance::colour(p.accent_fill).lerp_to_gamma(appearance::colour(w.primary_hover), amount)
    };
    (fill, appearance::colour(p.on_accent), edge)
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
    fn ui(mut self, ui: &mut Ui) -> Response {
        if let Some(view) = ViewTheme::current(ui.stack())
            && view.forced_colours.is_some()
        {
            if matches!(self.kind, Kind::Primary(_)) {
                self.kind = Kind::Primary(view.palette);
            } else if matches!(self.kind, Kind::Destructive) {
                self.kind = Kind::Standard;
            } else if matches!(self.kind, Kind::QuietDestructive) {
                self.kind = Kind::Flat;
            }
        }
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
