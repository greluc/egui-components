use egui::{FontId, Margin, Rect, TextStyle, Ui, Vec2};
use flieder_design::{ControlRole, ControlSize, Density, metrics};

use crate::ViewTheme;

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
    /// Per-side label padding for this control role.
    pub padding: Vec2,
    attached: bool,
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
        let marker = if role == ControlRole::WorkspaceTab {
            Some(metrics::WORKSPACE_TAB)
        } else if role == ControlRole::PanelTab {
            Some(metrics::PANEL_TAB)
        } else {
            None
        };
        let padding = ViewTheme::metrics(ui.stack(), role).map_or_else(
            || {
                let mut padding = ui.spacing().button_padding;
                if let Some(width) = marker {
                    padding.y = f32::from(width);
                }
                padding
            },
            |overrides| {
                size.visual = size.visual.max(f32::from(overrides.height));
                egui::vec2(
                    f32::from(overrides.horizontal),
                    f32::from(overrides.vertical),
                )
            },
        );
        let padding = Margin::from(padding).left_top();
        let content = padding.y.mul_add(2.0, line);
        size.visual = size.visual.max(content);
        size.target = size.target.max(size.visual);
        let minimum = egui::vec2(density.target().max(target.x), size.target.max(target.y));
        Self {
            size,
            font,
            minimum,
            padding,
            attached: marker.is_some(),
        }
    }

    pub(crate) fn label_size(&self, ui: &Ui, label: &str, width: f32) -> Vec2 {
        let inset = self.padding * 2.0;
        let galley = ui.painter().layout(
            label.to_owned(),
            self.font.clone(),
            ui.visuals().text_color(),
            (width - inset.x).max(1.0),
        );
        self.minimum.max(inset + galley.size())
    }

    /// Keeps tabs flush with the lower edge and centres other controls inside the target.
    #[must_use]
    pub fn surface(&self, allocation: Rect) -> Rect {
        if self.attached {
            let mut face = allocation;
            face.min.y = allocation.bottom() - self.size.visual.min(allocation.height());
            return face;
        }
        let inset = (self.size.target - self.size.visual) * 0.5;
        allocation.shrink2(egui::vec2(0.0, inset))
    }
}
