//! Local HTML and events crossing the native page boundary.

use eframe::CreationContext;
use egui::{Context, Id, Ui};
use egui_webview::{Error, WebViewEvent, WebViewInstance, WebViewSource};
use flieder_egui::design::{Density, Palette};
use flieder_egui_integrations::webview;

const TOKENS: &str = include_str!("../../../../web/tokens.css");
const ARTICLE: &str = include_str!("report.html");

pub(super) struct Handbook {
    page: WebViewInstance,
    applied: Option<(Palette, Density)>,
    observed: Option<String>,
}

impl Handbook {
    pub(super) fn try_new(cc: &CreationContext<'_>) -> Result<Self, Error> {
        let source = WebViewSource::Html(format!(
            "<!doctype html><html lang=\"en-GB\"><meta charset=\"utf-8\"><style>{TOKENS}</style>{ARTICLE}</html>"
        ));
        let page = WebViewInstance::new(
            &cc.egui_ctx,
            Id::unique("handbook"),
            &source,
            cc.embedded_views(),
        )?;
        Ok(Self {
            page,
            applied: None,
            observed: None,
        })
    }

    pub(super) fn place(&mut self, context: &Context, output: &egui::FullOutput) {
        self.page
            .place(context, &output.platform_output.embedded_views);
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        palette: &Palette,
        density: Density,
    ) -> Result<(), String> {
        let response = self.page.ui(ui, ui.available_size());
        for event in response.events {
            match event {
                WebViewEvent::Loading { .. } => self.observed = None,
                WebViewEvent::Loaded { .. } => self.applied = None,
                WebViewEvent::Message(observed) => self.observed = Some(observed),
                WebViewEvent::LoadFailed { error, .. } => return Err(error.to_string()),
                WebViewEvent::Crashed { error } => return Err(error.to_string()),
                WebViewEvent::CommandFailed { error, .. } => return Err(error.to_string()),
                WebViewEvent::NewWindowRequested { .. } => {
                    return Err("Unexpected navigation".into());
                }
            }
        }
        if self.applied != Some((*palette, density)) {
            self.observed = None;
            let name = if density == Density::Compact {
                "compact"
            } else if density == Density::Touch {
                "touch"
            } else {
                "comfortable"
            };
            self.page.evaluate_script(format!(
                "document.documentElement.dataset.density = '{name}'"
            ));
            webview::apply_palette(&mut self.page, palette);
            self.applied = Some((*palette, density));
        }
        Ok(())
    }

    pub(super) fn backend(&self) -> &'static str {
        self.page.backend_name()
    }

    pub(super) fn observation(&self) -> Option<&str> {
        self.observed.as_deref()
    }

    pub(super) fn matches(&self, palette: &Palette, density: Density) -> bool {
        let expected = format!(
            "{} rgb({}, {}, {}) rgb({}, {}, {}) rgb({}, {}, {}) {}px",
            palette.mode.token_name(),
            palette.canvas.red,
            palette.canvas.green,
            palette.canvas.blue,
            palette.text.red,
            palette.text.green,
            palette.text.blue,
            palette.accent.red,
            palette.accent.green,
            palette.accent.blue,
            density.target()
        );
        self.observation() == Some(&expected)
    }
}
