//! Offline gallery of five tasks using the public workspace controls.

/// Panels and data for the example.
pub mod cards;
/// Synthetic plan and timetable.
pub mod diagram;
/// Window layout of the interactive gallery.
pub mod gallery;
/// Simulated commands on the protected layer.
pub mod guard;
#[path = "../shared/native.rs"]
pub mod native;

use std::error::Error;

use eframe::{App, Frame, NativeOptions};
use egui::{Ui, ViewportBuilder};
use flieder_egui::design::Mode;

use crate::gallery::Gallery;

impl App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.show(ui));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    if let Some(directory) = native::evidence("workspaces")? {
        return capture(&directory);
    }
    let app = Gallery::new(Mode::Dark)?;
    let options = NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([1280.0, 900.0]),
        ..NativeOptions::default()
    };
    eframe::run_native(
        "Flieder",
        options,
        Box::new(|cc| {
            native::install(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )?;
    Ok(())
}

fn capture(directory: &std::path::Path) -> Result<(), Box<dyn Error>> {
    use egui_kittest::Harness;
    for mode in Mode::ALL {
        actions(directory, mode)?;
        let mut host = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_context_setup(native::install)
            .build_ui_state(|ui, app: &mut Gallery| app.show(ui), Gallery::new(mode)?);
        for size in [
            egui::vec2(1280.0, 900.0),
            egui::vec2(800.0, 600.0),
            egui::vec2(400.0, 300.0),
        ] {
            host.set_size(size);
            for task in 0..5 {
                host.state_mut().task = task;
                host.run();
                host.render()?.save(directory.join(format!(
                    "{}-{task}-{}.png",
                    mode.token_name(),
                    size.x
                )))?;
            }
        }
    }
    Ok(())
}

fn actions(directory: &std::path::Path, mode: Mode) -> Result<(), Box<dyn Error>> {
    use egui_kittest::Harness;
    use flieder_egui::design::Palette;
    use flieder_egui::segmented::PreviewState;
    use flieder_egui::{Action, Density, Motion, ViewTheme, inputs};
    for (name, state) in [
        ("rest", PreviewState::Rest),
        ("hover", PreviewState::Hovered),
        ("pressed", PreviewState::Pressed),
        ("focus", PreviewState::Focused),
        ("disabled", PreviewState::Disabled),
    ] {
        let mut host = Harness::builder()
            .with_size([360.0, 94.0])
            .with_context_setup(native::install)
            .build_ui(move |ui| {
                let palette = Palette::brand(mode);
                ViewTheme::new(palette, Density::Touch, Motion::Reduced).apply(ui.style_mut());
                ui.painter()
                    .rect_filled(ui.content_rect(), 0.0, ui.visuals().window_fill);
                egui::Frame::new().inner_margin(12).show(ui, |ui| {
                    inputs::preview(ui, state, |ui| {
                        ui.horizontal(|ui| {
                            ui.add(Action::new(egui::Id::unique("print"), "Drucken"));
                            ui.add(Action::primary(
                                egui::Id::unique("export"),
                                "Export",
                                &palette,
                            ));
                            ui.add(Action::destructive(egui::Id::unique("delete"), "Löschen"));
                        });
                    });
                });
            });
        host.run();
        host.render()?
            .save(directory.join(format!("{}-action-{name}.png", mode.token_name())))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use flieder_egui::design::Mode;

    use super::{Gallery, native};

    #[test]
    fn pause_resume_and_emergency_stop_are_independent() -> Result<(), Box<dyn Error>> {
        let mut host = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_context_setup(native::install)
            .build_ui_state(
                |ui, app: &mut Gallery| app.show(ui),
                Gallery::new(Mode::Dark)?,
            );
        host.state_mut().task = 1;
        host.run();
        for (caption, expected) in [("Pause", true), ("Fortsetzen", false)] {
            host.get_by_role_and_label(Role::Button, caption)
                .click_accesskit();
            host.run();
            assert_eq!(host.state().paused, expected, "{caption}");
        }
        host.get_by_role_and_label(Role::Button, "Not-Halt").click();
        host.run();
        assert!(host.state().paused, "host received the guarded action");
        Ok(())
    }

    #[test]
    fn locomotive_stop_leaves_the_rest_of_the_simulation_running() -> Result<(), Box<dyn Error>> {
        let mut host = Harness::builder()
            .with_size([400.0, 300.0])
            .with_context_setup(native::install)
            .build_ui_state(
                |ui, app: &mut Gallery| app.show(ui),
                Gallery::new(Mode::Dark)?,
            );
        host.state_mut().task = 4;
        host.state_mut().speed = 38.0;
        host.run();
        host.get_by_role_and_label(Role::Button, "Lokstopp")
            .click_accesskit();
        host.run();
        assert!(
            host.state().speed.abs() < f64::EPSILON && !host.state().paused,
            "local stop"
        );
        host.get_by_role_and_label(Role::Button, "Strom aus")
            .click_accesskit();
        host.run();
        assert_eq!(host.state().note, "Gleisstrom aus", "power feedback");
        assert!(
            !host.state().paused && !host.state().powered,
            "power is independent of the clock"
        );
        Ok(())
    }

    #[test]
    fn changing_languages_preserves_the_active_task_and_simulated_stop()
    -> Result<(), Box<dyn Error>> {
        for mode in Mode::ALL {
            for size in [
                egui::vec2(1280.0, 900.0),
                egui::vec2(800.0, 600.0),
                egui::vec2(400.0, 300.0),
            ] {
                for scale in [1.0, 3.0] {
                    let mut host = Harness::builder()
                        .with_size(size)
                        .with_pixels_per_point(2.0)
                        .with_context_setup(move |ctx| {
                            native::install(ctx);
                            ctx.all_styles_mut(|style| {
                                for font in style.text_styles.values_mut() {
                                    font.size *= scale;
                                }
                            });
                        })
                        .build_ui_state(|ui, app: &mut Gallery| app.show(ui), Gallery::new(mode)?);
                    for task in 0..5 {
                        host.state_mut().task = task;
                        for english in [false, true] {
                            host.state_mut().english = english;
                            host.run();
                            let stop = host.get_by_role_and_label(
                                Role::Button,
                                if english {
                                    "Emergency stop"
                                } else {
                                    "Not-Halt"
                                },
                            );
                            let rect = stop.rect();
                            assert!(
                                rect.width() >= 48.0
                                    && rect.height() >= 48.0
                                    && rect.right() <= size.x
                                    && rect.bottom() <= size.y,
                                "{mode:?} {size:?} {rect:?}"
                            );
                            assert_eq!(
                                host.state().task,
                                task,
                                "stable workspace on locale change"
                            );
                            if task == 4 && (size.x < 900.0 || scale > 1.0) {
                                let local = host
                                    .get_by_role_and_label(
                                        Role::Button,
                                        if english { "Loco stop" } else { "Lokstopp" },
                                    )
                                    .rect();
                                assert!(
                                    local.left() >= 0.0
                                        && local.bottom() <= size.y
                                        && !local.intersects(rect),
                                    "{size:?} {local:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
