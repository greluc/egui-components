//! Desktop composition and ownership of user preferences.

use std::error::Error;

use eframe::{App, CreationContext, Frame as AppFrame};
use egui::{
    Align2, CentralPanel, Context, FontDefinitions, FontId, Frame, FullOutput, Id, RichText,
    ScrollArea, Theme, Ui, Vec2, ViewportCommand,
};
use flieder_egui::design::{Mode, Palette, Preference};
use flieder_egui::i18n::Catalogue;
use flieder_egui::{ViewTheme, appearance, mode_picker, typography};
use flieder_egui_integrations::icons;

use crate::controls::Controls;
use crate::handbook::Handbook;
use crate::smoke::Capture;
use crate::theme_settings::ThemeSettings;
use crate::workspace::{View, Workspace};

const INFO: &str = "\u{E001}";
const ICON_SIZE: f32 = 20.0;

pub(super) struct Studio<'report> {
    labels: Catalogue,
    controls: Controls,
    preference: Preference,
    themes: ThemeSettings,
    applied: Option<ViewTheme>,
    view: View,
    workspace: Workspace,
    guide: Handbook,
    capture: Option<Capture<'report>>,
    error: Option<String>,
}

impl<'report> Studio<'report> {
    pub(super) fn try_new(
        cc: &CreationContext<'_>,
        capture: Option<Capture<'report>>,
    ) -> Result<Self, Box<dyn Error + Send + Sync>> {
        let mut fonts = FontDefinitions::default();
        typography::install(&mut fonts);
        cc.egui_ctx.set_fonts(fonts);
        let info = icons::glyph(include_bytes!("../../../flieder-egui/assets/tabler/info-circle.svg"))?;
        cc.egui_ctx.add_glyph_rasterizer(info.into_rasterizer(INFO));
        cc.egui_ctx.all_styles_mut(typography::apply);
        appearance::install(&cc.egui_ctx);
        Ok(Self {
            labels: Catalogue::try_new("en-GB", [])?,
            controls: Controls::try_new()?,
            preference: Preference::System,
            themes: ThemeSettings::default(),
            applied: None,
            view: View::Overview,
            workspace: Workspace::new(),
            guide: Handbook::try_new(cc)?,
            capture,
            error: None,
        })
    }

    fn mode(&self, ctx: &Context) -> Mode {
        let system = ctx.system_theme().map(|theme| match theme {
            Theme::Light => Mode::Light,
            Theme::Dark => Mode::Dark,
        });
        self.preference.resolve(system, Mode::Dark)
    }

    fn navigation(&mut self, ui: &mut Ui, palette: &Palette) {
        Frame::new()
            .fill(appearance::colour(self.themes.header_fill()))
            .inner_margin(20)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let ink = appearance::colour(palette.on_accent);
                ui.label(RichText::new("greluc    /    Flieder").color(ink));
                ui.label(
                    RichText::new("Review activity")
                        .heading()
                        .size(30.0)
                        .color(ink),
                );
                ui.horizontal(|ui| {
                    let (_, rect) = ui.allocate_space(Vec2::splat(ICON_SIZE));
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        INFO,
                        FontId::proportional(ICON_SIZE),
                        ink,
                    );
                    ui.label(RichText::new("Illustrative project data").color(ink));
                });
            });
        mode_picker::show(ui, Id::unique("mode"), &mut self.preference, |key| {
            self.labels.label(key)
        });
        self.view.choose(ui);
    }

    fn content(&mut self, ui: &mut Ui, palette: &Palette) -> Result<(), String> {
        ScrollArea::vertical()
            .id_salt("navigation")
            .max_height(ui.available_height() * 0.5)
            .auto_shrink([false, true])
            .show(ui, |ui| self.navigation(ui, palette));
        ui.separator();
        match self.view {
            View::Guide => self.guide.show(ui, palette),
            View::Theme => {
                ScrollArea::vertical()
                    .id_salt("theme-settings")
                    .show(ui, |ui| self.themes.show(ui, &self.labels));
                Ok(())
            }
            View::Controls => {
                ScrollArea::vertical()
                    .id_salt("controls")
                    .show(ui, |ui| self.controls.show(ui, palette));
                Ok(())
            }
            View::Overview | View::Archive | View::Dock | View::Tiles => {
                self.workspace.show(ui, self.view)
            }
        }
    }
}

pub(super) fn sync(ctx: &Context, applied: &mut Option<ViewTheme>, next: ViewTheme) {
    if *applied != Some(next) {
        ctx.all_styles_mut(|style| next.apply(style));
        *applied = Some(next);
    }
}

impl App for Studio<'_> {
    fn logic(&mut self, ctx: &Context, _frame: &mut AppFrame) {
        if let Some(check) = &self.capture {
            self.preference = Preference::Fixed(check.mode());
            self.themes.select(check.theme());
            self.view = if check.show_page() {
                View::Guide
            } else {
                View::Overview
            };
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
        }
        let next = self.themes.resolve(self.mode(ctx));
        sync(ctx, &mut self.applied, next);
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut AppFrame) {
        let Some(active) = self.applied else {
            return;
        };
        let result = CentralPanel::default()
            .show(ui, |ui| {
                if let Some(message) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, message);
                }
                self.content(ui, &active.palette)
            })
            .inner;
        if let Some(check) = &mut self.capture {
            if let Err(error) = result.and_then(|()| check.advance(ui.ctx(), &self.guide)) {
                check.finish(ui.ctx(), Err(error));
            }
        } else if let Err(message) = result {
            self.error = Some(message);
        }
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) {
        self.guide.place(ctx, output);
    }
}
