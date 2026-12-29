//! Text-coloured Tabler outlines with localised button names.

use std::f32::consts::{FRAC_PI_2, PI};

use egui::accesskit::Role;
use egui::{
    Button, ColorImage, Id, Image, Pos2, Rect, Response, TextureHandle, TextureOptions, Ui,
    UiBuilder, Vec2, WidgetInfo,
};
use egui_extras::SvgGlyph;
use flieder_design::ControlRole;

use crate::{ControlLayout, ViewTheme};

/// MIT notice for the bundled Tabler originals.
pub const LICENCE: &str = include_str!("../assets/tabler/LICENSE");

/// Drawing size in logical points, independent of the hit area.
#[derive(Clone, Copy, Debug, Default, Hash, Eq, PartialEq)]
pub enum IconSize {
    /// Sixteen-point menu artwork.
    Small,
    /// Twenty-point inline artwork.
    Medium,
    /// Twenty-four-point toolbar artwork.
    #[default]
    Large,
}

impl IconSize {
    pub(crate) const fn points(self) -> f32 {
        match self {
            Self::Small => 16.0,
            Self::Medium => 20.0,
            Self::Large => 24.0,
        }
    }
}

/// Rotation about the centre of an outline.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Turn {
    /// Keep the source orientation.
    #[default]
    Upright,
    /// Rotate right by 90 degrees.
    Clockwise,
    /// Rotate by 180 degrees.
    Half,
    /// Rotate left by 90 degrees.
    Anticlockwise,
}

impl Turn {
    const fn radians(self) -> f32 {
        match self {
            Self::Upright => 0.0,
            Self::Clockwise => FRAC_PI_2,
            Self::Half => PI,
            Self::Anticlockwise => -FRAC_PI_2,
        }
    }
}

macro_rules! outlines {
    ($($role:ident => $file:literal),+ $(,)?) => {
        /// Shared interface meanings independent of product and safety symbols.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        #[non_exhaustive]
        pub enum Icon {
            $(#[doc = concat!("Tabler outline `", $file, "`.")]
            $role,)+
        }
        impl Icon {
            /// All registered meanings.
            pub const ALL: &'static [Self] = &[$(Self::$role,)+];

            /// Original scalable artwork on the 24-unit grid.
            #[must_use]
            pub const fn svg(self) -> &'static [u8] {
                match self {
                    $(Self::$role => include_bytes!(concat!("../assets/tabler/", $file, ".svg")),)+
                }
            }
        }
    };
}

outlines! {
    Error => "alert-circle",
    Warning => "alert-triangle",
    Success => "circle-check",
    Information => "info-circle",
    Help => "help-circle",
    Undo => "arrow-back-up",
    Redo => "arrow-forward-up",
    Save => "device-floppy",
    Delete => "trash",
    Settings => "settings",
    Search => "search",
    ZoomIn => "zoom-in",
    ZoomOut => "zoom-out",
    ZoomToFit => "zoom-scan",
    Select => "pointer",
    Pan => "hand-move",
    Measure => "ruler-measure",
    Locked => "lock",
    Unlocked => "lock-open",
    Show => "eye",
    Hide => "eye-off",
    Layers => "layers-subtract",
    Hardware => "plug-connected",
    Processor => "cpu",
    Block => "hand-stop",
    Light => "bulb",
    Sound => "volume",
    Export => "file-export",
    Print => "printer",
    Shortcuts => "keyboard",
    Accessibility => "accessible",
    Add => "plus",
    Remove => "minus",
    Close => "x",
    Confirm => "check",
    Expand => "chevron-down",
    Submenu => "chevron-right",
    MoreActions => "dots",
    Video => "video",
    Grid => "layout-grid",
    Snapshot => "camera",
    Record => "player-record",
    StopRecording => "player-stop",
    Retry => "refresh",
    NewWindow => "app-window",
    FullScreen => "maximize",
    LeaveFullScreen => "minimize",
}

impl Icon {
    /// Renders a square monochrome mask at the requested display scale.
    ///
    /// # Errors
    /// Returns an error for invalid artwork or an unsupported resolution.
    pub fn rasterize(self, size: IconSize, pixels_per_point: f32) -> Result<ColorImage, String> {
        SvgGlyph::from_bytes(self.svg())?
            .with_color(false)
            .rasterize(size.points() * pixels_per_point)
            .map(|glyph| glyph.bitmap.image)
            .ok_or_else(|| format!("Unsupported scale for {self:?}"))
    }

    pub(crate) fn texture(self, ui: &Ui, size: IconSize) -> Result<TextureHandle, String> {
        let id = Id::unique(("flieder.icon", self, size));
        let scale = ui.ctx().pixels_per_point();
        if let Some(texture) = ui.data_mut(|data| data.get_temp::<TextureHandle>(id))
            && (texture.resolution_vec2().x - (size.points() * scale).round()).abs() < f32::EPSILON
        {
            return Ok(texture);
        }
        let image = self.rasterize(size, scale)?;
        let texture =
            ui.ctx()
                .load_texture(format!("flieder.{self:?}"), image, TextureOptions::LINEAR);
        ui.data_mut(|data| data.insert_temp(id, texture.clone()));
        Ok(texture)
    }

    /// Draws a decorative outline in the current text colour without allocating a target.
    ///
    /// # Errors
    /// Propagates rasterisation errors.
    pub fn paint(self, ui: &Ui, centre: Pos2, size: IconSize, turn: Turn) -> Result<(), String> {
        let texture = self.texture(ui, size)?;
        let extent = Vec2::splat(size.points());
        Image::from_texture((texture.id(), extent))
            .tint(ui.visuals().text_color())
            .rotate(turn.radians(), Vec2::splat(0.5))
            .paint_at(ui, Rect::from_center_size(centre, extent));
        Ok(())
    }

    /// Shows a keyboard-operable toolbar action with a localised accessible name and tooltip.
    ///
    /// # Errors
    /// Returns an error for a blank name or an unsupported display scale.
    pub fn button(
        self,
        ui: &mut Ui,
        id: Id,
        name: &str,
        size: IconSize,
    ) -> Result<Response, String> {
        if name.trim().is_empty() {
            return Err("An icon button needs a localised name".into());
        }
        ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
            let layout = ControlLayout::new(ui, ControlRole::Toolbar);
            let response = ui.add(Button::new("").min_size(layout.minimum));
            self.paint(ui, response.rect.center(), size, Turn::Upright)?;
            response.widget_info(|| WidgetInfo::labeled(Role::Button, response.enabled(), name));
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_role(Role::Button);
                node.set_label(name);
            });
            if response.has_focus() {
                ViewTheme::paint_focus(
                    ui,
                    &response,
                    ViewTheme::controls(ui.stack()).map(|pack| pack.focus),
                );
            }
            Ok(response.on_hover_text(name))
        })
        .inner
    }
}
