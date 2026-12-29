use egui::{FontId, Rect, TextStyle, Ui, Vec2};
use flieder_design::{ControlRole, ControlSize, Density, metrics};

/// Single-line sizing shared by custom controls, tables and virtual rows.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ControlLayout {
    /// The role's dimensions before measuring text.
    pub size: ControlSize,
    /// Host family with the resolved control size and any text enlargement.
    pub font: FontId,
    /// Minimum allocation including the hit area and measured line height.
    pub minimum: Vec2,
}

impl ControlLayout {
    /// Measures the current style after applying [`crate::appearance::layout`].
    #[must_use]
    pub fn new(ui: &Ui, role: ControlRole) -> Self {
        let target = ui.spacing().interact_size;
        let density = if target.y >= Density::Touch.target() {
            Density::Touch
        } else if target.y >= Density::Comfortable.target() {
            Density::Comfortable
        } else {
            Density::Compact
        };
        let mut size = density.size(role);
        let style = ui.style();
        let mut font = style
            .override_font_id
            .clone()
            .unwrap_or_else(|| TextStyle::Button.resolve(style));
        let base = f32::from(metrics::BODY);
        if font.size <= base {
            font.size = size.label;
        } else {
            font.size = font.size.max(size.label * (font.size / base));
        }
        let line = ui.fonts_mut(|fonts| fonts.row_height(&font));
        let content = ui.spacing().button_padding.y.mul_add(2.0, line);
        size.visual = size.visual.max(content);
        size.target = size.target.max(size.visual);
        let minimum = egui::vec2(density.target().max(target.x), size.target.max(target.y));
        Self {
            size,
            font,
            minimum,
        }
    }

    /// Centres the visible surface inside a target with extra room for interaction.
    #[must_use]
    pub fn surface(&self, allocation: Rect) -> Rect {
        let inset = (self.size.target - self.size.visual) * 0.5;
        allocation.shrink2(egui::vec2(0.0, inset))
    }
}
