use egui::accesskit::Live;
use egui::epaint::RectShape;
use egui::{
    Button, Color32, Id, Response, RichText, Shape, Stroke, StrokeKind, Ui, UiBuilder, Widget,
};
use flieder_design::{ControlColours, ControlRole, Palette};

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
            polite: false,
            kind: Kind::Standard,
        }
    }

    /// Supplies the full localised name for a shortened or line-broken caption.
    pub const fn accessible_name(mut self, name: &'label str) -> Self {
        self.name = Some(name);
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
        ControlLayout::new(
            ui,
            if matches!(self.kind, Kind::Toolbar) {
                ControlRole::Toolbar
            } else {
                ControlRole::Action
            },
        )
    }

    /// Measures the natural single-line target including padding and minimum size.
    #[must_use]
    pub fn width(&self, ui: &Ui) -> f32 {
        natural_width(ui, self.label, &self.layout(ui))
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
            Kind::Standard | Kind::Toolbar => (Button::new(self.label), normal),
            Kind::Destructive => {
                let ink = visuals.error_fg_color;
                let button = Button::new(RichText::new(self.label).color(ink))
                    .fill(visuals.widgets.inactive.weak_bg_fill)
                    .stroke(Stroke::new(2.0, ink));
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
                let mut edge = visuals.widgets.active.bg_stroke;
                if let Some(pack) = controls {
                    edge.color = appearance::colour(pack.edge);
                }
                let button = Button::new(RichText::new(self.label).color(ink))
                    .fill(fill)
                    .stroke(edge);
                (button, ink)
            }
        }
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

impl Widget for Action<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let toolbar = matches!(self.kind, Kind::Toolbar);
        let layout = self.layout(ui);
        wrap_row(ui, self.label, &layout);
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            ui.style_mut().override_font_id = Some(layout.font.clone());
            let controls = ViewTheme::controls(ui.stack());
            let (button, ink) = self.button(ui, controls);
            let button = button.wrap().min_size(layout.minimum);
            let response = if toolbar && layout.size.visual < layout.size.target {
                let background = ui.painter().add(Shape::Noop);
                let response = ui.add(
                    button
                        .frame(true)
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::NONE),
                );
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
            } else {
                ui.add(button)
            };
            if let Some(name) = self.name.filter(|name| !name.trim().is_empty()) {
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_label(name));
            }
            if matches!(self.kind, Kind::Link) {
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_role(egui::accesskit::Role::Link);
                });
            }
            if self.polite {
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_live(Live::Polite));
            }
            if matches!(self.kind, Kind::Toggle(true)) {
                let edge = response.rect.shrink(4.0);
                ui.painter().line_segment(
                    [edge.left_bottom(), edge.right_bottom()],
                    Stroke::new(2.0, ink),
                );
            }
            if matches!(self.kind, Kind::Primary { .. } | Kind::Destructive)
                && (response.hovered() || response.is_pointer_button_down_on())
            {
                let width = if response.is_pointer_button_down_on() {
                    2.0
                } else {
                    1.0
                };
                ui.painter().rect_stroke(
                    response.rect.shrink(2.0),
                    ui.visuals().widgets.active.corner_radius,
                    Stroke::new(width, ink),
                    StrokeKind::Inside,
                );
            }
            if !response.enabled() {
                let edge = response.rect.shrink(4.0);
                ui.painter().extend(Shape::dashed_line(
                    &[edge.left_top(), edge.right_top()],
                    Stroke::new(1.0, ink),
                    4.0,
                    3.0,
                ));
            }
            if response.has_focus() {
                ViewTheme::paint_focus(ui, &response, controls.map(|pack| pack.focus));
            }
            response
        })
        .inner
    }
}

// An explicit identity scope starts at the current cursor, even when the row is full.
fn wrap_row(ui: &mut Ui, label: &str, layout: &ControlLayout) {
    if !ui.layout().is_horizontal() || !ui.layout().main_wrap() {
        return;
    }
    let remaining = ui.available_size_before_wrap().x;
    if remaining >= ui.available_width() {
        return;
    }
    if remaining < natural_width(ui, label, layout) {
        ui.end_row();
    }
}

fn natural_width(ui: &Ui, label: &str, layout: &ControlLayout) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        layout.font.clone(),
        ui.visuals().text_color(),
    );
    let width = ui.spacing().button_padding.x.mul_add(2.0, galley.size().x);
    layout.minimum.x.max(width)
}
