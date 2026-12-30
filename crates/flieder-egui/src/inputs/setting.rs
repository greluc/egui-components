use egui::accesskit::{Role, Toggled};
use egui::{
    Checkbox, Id, InnerResponse, Rect, Response, Sense, StrokeKind, Ui, UiBuilder, WidgetInfo,
};
use flieder_design::ControlRole;

use super::option;
use crate::{ControlLayout, ViewTheme, appearance};

/// Shows a two-state or mixed checkbox and returns the requested binary state.
#[must_use]
pub fn check(ui: &mut Ui, id: Id, label: &str, state: Toggled) -> Option<bool> {
    Setting::new(id, label).check(ui, state)
}

/// A labelled setting with an optional explanation supplied by the host.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Setting<'copy> {
    id: Id,
    label: &'copy str,
    hint: Option<&'copy str>,
}

impl<'copy> Setting<'copy> {
    /// Associates the setting with a stable viewport-local identity.
    pub const fn new(id: Id, label: &'copy str) -> Self {
        Self {
            id,
            label,
            hint: None,
        }
    }

    /// Shows a visible hint and attaches it to the control as its accessible description.
    pub const fn with_hint(mut self, hint: Option<&'copy str>) -> Self {
        self.hint = hint;
        self
    }

    /// Returns the requested binary state when a checkbox is activated, selecting a mixed value.
    #[must_use]
    pub fn check(self, ui: &mut Ui, state: Toggled) -> Option<bool> {
        self.check_response(ui, state).inner
    }

    /// Returns the focusable checkbox and the requested change.
    #[must_use]
    pub fn check_response(self, ui: &mut Ui, state: Toggled) -> InnerResponse<Option<bool>> {
        self.show(ui, state, |ui, layout| {
            ui.spacing_mut().interact_size = layout.minimum;
            ui.style_mut().override_font_id = Some(layout.font);
            let mut checked = state == Toggled::True;
            ui.add(Checkbox::new(&mut checked, self.label).indeterminate(state == Toggled::Mixed))
        })
    }

    /// Returns the requested on or off state for a setting that takes effect immediately.
    #[must_use]
    pub fn switch(self, ui: &mut Ui, on: bool) -> Option<bool> {
        self.switch_response(ui, on).inner
    }

    /// Returns the focusable switch and the requested change.
    #[must_use]
    pub fn switch_response(self, ui: &mut Ui, on: bool) -> InnerResponse<Option<bool>> {
        self.show(ui, on.into(), |ui, layout| {
            switch(ui, layout, self.label, on)
        })
    }

    fn show(
        self,
        ui: &mut Ui,
        state: Toggled,
        draw: impl FnOnce(&mut Ui, ControlLayout) -> Response,
    ) -> InnerResponse<Option<bool>> {
        ui.scope_builder(UiBuilder::new().scope_id(self.id), |ui| {
            let layout = ControlLayout::new(ui, ControlRole::Action);
            let response = draw(ui, layout);
            if response.enabled() && response.clicked() {
                response.request_focus();
            }
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_toggled(state));
            ViewTheme::paint_input(ui, &response, false);
            ViewTheme::paint_hint(ui, &response, self.hint);
            InnerResponse {
                inner: (response.enabled() && response.clicked()).then_some(state != Toggled::True),
                response,
            }
        })
        .inner
    }
}

fn switch(ui: &mut Ui, layout: ControlLayout, label: &str, on: bool) -> Response {
    let height = ui.spacing().icon_width;
    let gutter = height.mul_add(2.0, ui.spacing().icon_spacing);
    let ink = ui.visuals().text_color();
    let label_text = ui.painter().layout(
        label.to_owned(),
        layout.font,
        ink,
        (ui.available_width() - gutter).max(1.0),
    );
    let size = egui::vec2(
        gutter + label_text.size().x,
        height.max(label_text.size().y),
    )
    .max(layout.minimum);
    let (row, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Switch, response.enabled(), label));
    let caption = row.left_center() + egui::vec2(gutter, -label_text.size().y * 0.5);
    ui.painter().galley(caption, label_text, ink);
    let track = Rect::from_center_size(
        row.left_center() + egui::vec2(height, 0.0),
        egui::vec2(2.0 * height, height),
    );
    let radius = height * 0.5;
    let visuals = ui.style().interact(&response);
    let (centre, fill, thumb) = if on {
        let fill = ui.visuals().table_selected_row_fill();
        let thumb = ViewTheme::controls(ui.stack()).map_or_else(
            || {
                let Some(palette) = ViewTheme::palette_for(ui) else {
                    return ink;
                };
                let marker = palette.workspace().marker;
                if marker.contrast(palette.selection) >= 3.0 {
                    appearance::colour(marker)
                } else {
                    ink
                }
            },
            |pack| appearance::colour(pack.selection.ink),
        );
        (track.right_center() - egui::vec2(radius, 0.0), fill, thumb)
    } else {
        (
            track.left_center() + egui::vec2(radius, 0.0),
            visuals.weak_bg_fill,
            visuals.text_color(),
        )
    };
    ui.painter()
        .rect(track, radius, fill, visuals.bg_stroke, StrokeKind::Inside);
    ui.painter().circle_filled(
        centre,
        visuals.bg_stroke.width.mul_add(-2.0, radius).max(1.0),
        thumb,
    );
    if ViewTheme::unavailable(ui) {
        option::dashed(ui, row);
    }
    response
}
