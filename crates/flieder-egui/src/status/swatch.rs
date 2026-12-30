use std::f32::consts::FRAC_1_SQRT_2;

use egui::accesskit::Role;
use egui::{Color32, Id, Mesh, Pos2, Response, Sense, Stroke, Ui, Vec2, WidgetInfo};

/// Shows a named, passive circle with a solid fill or a top-left to bottom-right gradient.
///
/// Supply a translated name, a diameter in points and one to 65,535 colours.
/// Returns `None` without allocating space for blank names, invalid colour counts,
/// non-finite sizes or a border that is negative or leaves no room for the fill.
pub fn swatch(
    ui: &mut Ui,
    id: Id,
    name: &str,
    diameter: f32,
    colours: &[Color32],
    border: Stroke,
) -> Option<Response> {
    let count = u16::try_from(colours.len()).ok()?;
    let &first = colours.first()?;
    if name.trim().is_empty() || !diameter.is_finite() || !border.width.is_finite() {
        return None;
    }
    let diameter = diameter.min(ui.available_width());
    if !(0.0..diameter * 0.5).contains(&border.width) {
        return None;
    }
    let (_, rect) = ui.allocate_space(Vec2::splat(diameter));
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, response.enabled(), name));
    if ui.is_rect_visible(rect) {
        let mut painter = ui.painter().with_clip_rect(rect);
        if !response.enabled() {
            painter.set_opacity(1.0);
        }
        let radius = (diameter - border.width) * 0.5;
        let centre = rect.center();
        if count == 1 {
            painter.circle(centre, radius, first, border);
        } else {
            painter.add(gradient(centre, radius, colours, count - 1));
            painter.circle_stroke(centre, radius, border);
        }
    }
    Some(response)
}

fn gradient(centre: Pos2, radius: f32, colours: &[Color32], intervals: u16) -> Mesh {
    // Each chord is perpendicular to the gradient. Every colour stop gets its own chord.
    const MIN_CHORDS: u16 = 32;
    let steps = MIN_CHORDS.div_ceil(intervals);
    let direction = Vec2::splat(FRAC_1_SQRT_2) * radius;
    let mut mesh = Mesh::default();
    let mut index = 0;
    for (segment, &[start, end]) in (0_u16..).zip(colours.array_windows()) {
        for step in u16::from(segment != 0)..=steps {
            let t = f32::from(step) / f32::from(steps);
            let fraction = (f32::from(segment) + t) / f32::from(intervals);
            let x = fraction.mul_add(2.0, -1.0);
            let midpoint = centre + direction * x;
            let side = direction.rot90() * x.mul_add(-x, 1.0).sqrt();
            let colour = start.lerp_to_gamma(end, t);
            mesh.colored_vertex(midpoint - side, colour);
            if index > 1 {
                mesh.add_triangle(index - 2, index - 1, index);
            }
            if side != Vec2::ZERO {
                mesh.colored_vertex(midpoint + side, colour);
                mesh.add_triangle(index, index - 1, index + 1);
                index += 1;
            }
            index += 1;
        }
    }
    mesh
}
