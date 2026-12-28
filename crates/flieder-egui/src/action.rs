use egui::{
    Button, Color32, CornerRadius, Id, Response, RichText, Shape, Stroke, StrokeKind, TextStyle,
    Ui, UiBuilder, Vec2, Widget,
};
use flieder_design::{Palette, metrics};

use crate::appearance;

const MINIMUM_TARGET: f32 = 24.0;

enum Kind {
    Standard,
    Toggle(bool),
    Primary { fill: Color32, ink: Color32 },
}

/// A wrapping, keyboard-operable action with a stable caller-owned identity.
/// Supply a unique ID per control across the viewport, independent of text and position.
#[must_use]
pub struct Action<'label> {
    id: Id,
    label: &'label str,
    kind: Kind,
}

impl<'label> Action<'label> {
    /// Creates a standard command button.
    pub const fn new(id: Id, label: &'label str) -> Self {
        Self {
            id,
            label,
            kind: Kind::Standard,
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
        use egui::NumExt;

        let size = ui
            .spacing()
            .interact_size
            .at_least(Vec2::splat(MINIMUM_TARGET));
        wrap_row(ui, self.label, size.x);
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            let accent = ui.visuals().widgets.active.bg_stroke;
            let button = match self.kind {
                Kind::Standard => Button::new(self.label),
                Kind::Toggle(selected) => Button::new(self.label)
                    .selected(selected)
                    .frame(true)
                    .frame_when_inactive(selected || ui.visuals().button_frame),
                Kind::Primary { fill, ink } => Button::new(RichText::new(self.label).color(ink))
                    .fill(fill)
                    .stroke(accent),
            };

            let response = ui.add(button.wrap().min_size(size));
            if matches!(self.kind, Kind::Toggle(true)) {
                let edge = response.rect.shrink(4.0);
                ui.painter().line_segment(
                    [edge.left_bottom(), edge.right_bottom()],
                    Stroke::new(2.0, ui.visuals().selection.stroke.color),
                );
            }
            if let Kind::Primary { ink, .. } = self.kind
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
                let colour = match self.kind {
                    Kind::Primary { ink, .. } => ink,
                    Kind::Standard | Kind::Toggle(_) => ui.visuals().text_color(),
                };
                let edge = response.rect.shrink(4.0);
                ui.painter().extend(Shape::dashed_line(
                    &[edge.left_top(), edge.right_top()],
                    Stroke::new(1.0, colour),
                    4.0,
                    3.0,
                ));
            }
            if response.has_focus() {
                focus(ui, &response, accent.color);
            }
            response
        })
        .inner
    }
}

fn focus(ui: &Ui, response: &Response, highlight: Color32) {
    let radius: CornerRadius = ui.visuals().widgets.active.corner_radius;
    let clearance = f32::from(metrics::FOCUS_GAP);
    let gap = Stroke::new(clearance, ui.visuals().panel_fill);
    ui.painter()
        .rect_stroke(response.rect, radius, gap, StrokeKind::Outside);
    ui.painter().rect_stroke(
        response.rect.expand(clearance),
        radius,
        Stroke::new(f32::from(metrics::FOCUS_WIDTH), highlight),
        StrokeKind::Outside,
    );
}

// An explicit identity scope starts at the current cursor, even when the row is full.
fn wrap_row(ui: &mut Ui, label: &str, minimum: f32) {
    if !ui.layout().is_horizontal() || !ui.layout().main_wrap() {
        return;
    }
    let remaining = ui.available_size_before_wrap().x;
    if remaining >= ui.available_width() {
        return;
    }
    let font = TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, ui.visuals().text_color());
    let width = ui.spacing().button_padding.x.mul_add(2.0, galley.size().x);
    if remaining < minimum.max(width) {
        ui.end_row();
    }
}
