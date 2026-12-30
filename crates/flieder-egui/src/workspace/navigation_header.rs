use egui::load::SizedTexture;
use egui::{Align, AsIdSalt, Image, Layout, RichText, TextStyle, Ui, WidgetText};

use super::surfaces;
use crate::navigation::{Bar, Event};

/// A host identity, workspace tabs, status and ordinary commands in a responsive header.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct NavigationHeader<'a> {
    name: &'a str,
    status: &'a str,
    mark: Option<SizedTexture>,
    mark_gap: Option<f32>,
}

impl<'a> NavigationHeader<'a> {
    /// Borrows the visible product name and optional status text for this frame.
    pub const fn new(name: &'a str, status: &'a str) -> Self {
        Self {
            name,
            status,
            mark: None,
            mark_gap: None,
        }
    }

    /// Adds a decorative host texture sized in logical points beside the name.
    pub const fn mark(mut self, texture: SizedTexture) -> Self {
        self.mark = Some(texture);
        self
    }

    /// Sets the gap in logical points between a visible mark and the name.
    /// Negative or non-finite values restore the horizontal item spacing.
    pub const fn mark_gap(mut self, points: f32) -> Self {
        self.mark_gap = if points.is_finite() && points >= 0.0 {
            Some(points)
        } else {
            None
        };
        self
    }

    /// Moves navigation below the identity and commands when the complete row cannot fit.
    /// Include command gaps in `reserved` and keep protected actions on their own surface.
    pub fn show<K: Copy + Eq + AsIdSalt, R>(
        self,
        ui: &mut Ui,
        tabs: Bar<'_, K>,
        selected: K,
        reserved: f32,
        commands: impl FnOnce(&mut Ui) -> R,
    ) -> (Option<Event<K>>, R) {
        surfaces::header_frame(ui)
            .show(ui, |ui| {
                let width = ui.available_width();
                ui.set_min_width(width);
                let gap = ui.spacing().item_spacing.x;
                let mark_gap = self.mark_gap.unwrap_or(gap);
                let name = || RichText::new(self.name).heading();
                let measure = |text: WidgetText| {
                    text.into_galley(ui, None, f32::INFINITY, TextStyle::Body)
                        .size()
                        .x
                        .ceil()
                };
                let title = measure(name().into());
                let mark = self.mark.filter(|image| {
                    image.size.is_finite()
                        && image.size.x > 0.0
                        && image.size.y > 0.0
                        && image.size.x + mark_gap + title <= width
                });
                let identity = title + mark.map_or(0.0, |image| image.size.x + mark_gap);
                let status = if self.status.is_empty() {
                    0.0
                } else {
                    measure(self.status.into()) + gap
                };
                let actions = if reserved > 0.0 { reserved + gap } else { 0.0 };
                let room = width - identity - gap - status - actions;
                let brand = |ui: &mut Ui| {
                    if let Some(texture) = mark {
                        let (_, rect) = ui.allocate_space(texture.size);
                        ui.add_space(mark_gap - gap);
                        Image::from_texture(texture).paint_at(ui, rect);
                    }
                    ui.label(name());
                };
                let trailing = |ui: &mut Ui| {
                    if !self.status.is_empty() {
                        ui.label(self.status);
                    }
                    commands(ui)
                };
                if room < tabs.tabs_width(ui, selected) {
                    let result = ui
                        .horizontal_wrapped(|ui| {
                            brand(ui);
                            trailing(ui)
                        })
                        .inner;
                    (tabs.tabs(ui, selected), result)
                } else {
                    ui.horizontal(|ui| {
                        brand(ui);
                        let event = ui
                            .allocate_ui_with_layout(
                                egui::vec2(room, ui.spacing().interact_size.y),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.set_min_width(room);
                                    tabs.tabs(ui, selected)
                                },
                            )
                            .inner;
                        (event, trailing(ui))
                    })
                    .inner
                }
            })
            .inner
    }
}
