use egui::{
    Context, Frame, Id, InnerResponse, Popup, Response, Stroke, StrokeKind, Style, Ui, UiBuilder,
    UiKind, UiStack, UiStackInfo, ViewportId,
};
use flieder_design::{ControlColours, Density, Focus, Palette, metrics};
#[cfg(feature = "theme-file")]
use flieder_design::{Mode, ThemeFile};

use crate::{Motion, appearance};

const CONTROLS: &str = "flieder.control-colours";

/// The resolved appearance of one view, including its detached pop-ups.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct ViewTheme {
    /// Common roles for painting and text selection.
    pub palette: Palette,
    /// Effective spacing for the available input devices.
    pub density: Density,
    /// Transition and scrolling preference.
    pub motion: Motion,
    /// Separate pack colours for links, outlines and selected items.
    pub controls: Option<ControlColours>,
}

impl ViewTheme {
    /// Resolves one mode from a validated file while retaining host layout preferences.
    #[cfg(feature = "theme-file")]
    #[must_use]
    pub const fn from_file(file: &ThemeFile, mode: Mode, density: Density, motion: Motion) -> Self {
        Self::new(*file.palette(mode), density, motion).with_controls(file.controls(mode))
    }

    /// Uses the common palette for all control states.
    #[must_use]
    pub const fn new(palette: Palette, density: Density, motion: Motion) -> Self {
        Self {
            palette,
            density,
            motion,
            controls: None,
        }
    }

    /// Adds independent control roles validated against this palette by the host.
    #[must_use]
    pub const fn with_controls(mut self, controls: ControlColours) -> Self {
        self.controls = Some(controls);
        self
    }

    /// Replaces the resolved snapshot and wakes its viewport when the appearance changes.
    /// Call from a host system or file change handler, then apply the snapshot before drawing.
    pub fn update(&mut self, ctx: &Context, viewport: ViewportId, next: Self) {
        if *self != next {
            *self = next;
            ctx.request_repaint_of(viewport);
        }
    }

    /// Applies native egui roles before creating panels.
    /// Use [`Self::scope`] for Flieder controls with independent focus and selection colours.
    pub fn apply(&self, style: &mut Style) {
        appearance::complete(style, &self.palette, self.density, self.motion);
        if let Some(controls) = self.controls {
            let visuals = &mut style.visuals;
            visuals.hyperlink_color = appearance::colour(controls.link);
            visuals.widgets.hovered.bg_stroke.color = appearance::colour(controls.edge);
            visuals.table.selected_row_fill = Some(appearance::colour(controls.selection.fill));
            if let Some(states) = controls.surfaces {
                let widgets = &mut visuals.widgets;
                for (widget, surface) in [
                    (&mut widgets.inactive, states.raised),
                    (&mut widgets.hovered, states.hovered),
                    (&mut widgets.active, states.pressed),
                    (&mut widgets.open, states.pressed),
                ] {
                    widget.bg_fill = appearance::colour(surface);
                    widget.weak_bg_fill = widget.bg_fill;
                }
                visuals.table.hovered_row_fill = Some(widgets.hovered.bg_fill);
            }
        }
    }

    /// Paints the view's canvas and content without changing siblings or the context.
    pub fn scope<R>(
        &self,
        ui: &mut Ui,
        id: Id,
        draw: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        ui.scope_builder(self.builder(ui).scope_id(id), |ui| {
            self.apply(ui.style_mut());
            Frame::new()
                .fill(ui.visuals().panel_fill)
                .show(ui, draw)
                .inner
        })
    }

    /// Styles the pop-up frame and its contents before either is drawn.
    pub fn popup<R>(
        &self,
        popup: Popup<'_>,
        draw: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        let theme = *self;
        popup
            .style(move |style: &mut Style| theme.apply(style))
            .show(|ui| ui.scope_builder(self.builder(ui), draw).inner)
    }

    fn builder(&self, ui: &Ui) -> UiBuilder {
        let builder = UiBuilder::new();
        if self.controls.is_none() && Self::controls(ui.stack()).is_none() {
            return builder;
        }
        // An explicit None shadows an outer pack when a nested preview uses the default.
        builder.ui_stack_info(UiStackInfo::default().with_tag_value(CONTROLS, self.controls))
    }

    pub(crate) fn detached_info(parent: &Ui, kind: UiKind) -> UiStackInfo {
        let info = UiStackInfo::new(kind);
        match Self::controls(parent.stack()) {
            Some(controls) => info.with_tag_value(CONTROLS, Some(controls)),
            None => info,
        }
    }

    pub(crate) fn controls(stack: &UiStack) -> Option<ControlColours> {
        stack
            .iter()
            .find_map(|node| node.tags().get_downcast::<Option<ControlColours>>(CONTROLS))
            .copied()
            .flatten()
    }

    /// Returns the control bounds including the full outer keyboard focus ring.
    #[must_use]
    pub fn focus_rect(response: &Response) -> egui::Rect {
        response
            .rect
            .expand(f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH))
    }

    /// Paints the focus ring within a tightly clipped custom control.
    pub fn focus_inside(ui: &Ui, response: &Response) {
        if response.enabled() && response.has_focus() {
            let rect = response
                .rect
                .shrink(f32::from(metrics::FOCUS_GAP + metrics::FOCUS_WIDTH));
            if rect.is_positive() {
                Self::ring(ui, rect, Self::controls(ui.stack()).map(|pack| pack.focus));
            }
        }
    }

    pub(crate) fn paint_focus(ui: &Ui, response: &Response, tones: Option<Focus>) {
        Self::ring(ui, response.rect, tones);
    }

    fn ring(ui: &Ui, rect: egui::Rect, tones: Option<Focus>) {
        let (inner, highlight) = tones.map_or_else(
            || {
                (
                    ui.visuals().panel_fill,
                    ui.visuals().widgets.active.bg_stroke.color,
                )
            },
            |focus| {
                (
                    appearance::colour(focus.inner),
                    appearance::colour(focus.ring),
                )
            },
        );
        let radius = ui.visuals().widgets.active.corner_radius;
        let clearance = f32::from(metrics::FOCUS_GAP);
        let gap = Stroke::new(clearance, inner);
        ui.painter()
            .rect_stroke(rect, radius, gap, StrokeKind::Outside);
        ui.painter().rect_stroke(
            rect.expand(clearance),
            radius,
            Stroke::new(f32::from(metrics::FOCUS_WIDTH), highlight),
            StrokeKind::Outside,
        );
    }
}
