//! Control size gallery with five static samples and a separate practice value.

use eframe::{App, Frame, NativeOptions};
use egui::{CentralPanel, Id, ScrollArea, Ui, ViewportBuilder};
use flieder_egui::design::{Capabilities, DensityPreference as Choice, Mode, Palette};
use flieder_egui::segmented::{Preview, PreviewState};
use flieder_egui::{Density, Motion, ViewTheme, density_picker, typography};

const SAMPLES: [(PreviewState, &str); 5] = [
    (PreviewState::Rest, "At rest"),
    (PreviewState::Hovered, "Pointer over Compact"),
    (PreviewState::Pressed, "Compact held down"),
    (PreviewState::Focused, "Keyboard focus on Compact"),
    (PreviewState::Disabled, "Compact unavailable"),
];

const fn label(option: Choice) -> &'static str {
    match option {
        Choice::Automatic => "Automatic",
        Choice::Compact => "Compact",
        Choice::Comfortable => "Comfortable",
        Choice::Touch => "Touch",
        _ => "Other",
    }
}

struct Gallery {
    practice: Choice,
}

impl App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let view = ViewTheme::new(Palette::brand(Mode::Light), Density::Touch, Motion::Reduced);
        view.apply(ui.style_mut());
        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.heading("Control size");
                for (state, name) in SAMPLES {
                    ui.label(name);
                    density_picker::preview(
                        ui,
                        Id::unique(("sample", state)),
                        name,
                        Preview {
                            selected: Choice::Automatic,
                            target: Choice::Compact,
                            state,
                        },
                        Capabilities::Hybrid,
                        Density::Comfortable,
                        label,
                    );
                }
                ui.separator();
                ui.label("Try a size");
                if let Some(next) = density_picker::show(
                    ui,
                    Id::unique("practice"),
                    "Try a size",
                    self.practice,
                    Capabilities::Hybrid,
                    Density::Comfortable,
                    label,
                ) {
                    self.practice = next;
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([620.0, 770.0]),
        ..NativeOptions::default()
    };
    eframe::run_native(
        "Control size",
        options,
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            typography::install(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            cc.egui_ctx.all_styles_mut(typography::apply);
            Ok(Box::new(Gallery {
                practice: Choice::Automatic,
            }))
        }),
    )
}
