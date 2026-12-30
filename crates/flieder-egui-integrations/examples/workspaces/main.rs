//! Offline gallery of five tasks using the public workspace controls.

/// Panels and data for the example.
pub mod cards;
/// Vehicle cards, inventory rows and the record navigator.
pub mod catalogue;
#[path = "../shared/devices.rs"]
pub mod devices;
/// Synthetic plan and timetable.
pub mod diagram;
/// Filters and comparison of the local demonstration stock.
pub mod filters;
/// Window layout of the interactive gallery.
pub mod gallery;
/// Simulated commands on the protected layer.
pub mod guard;
/// Vector illustrations for the demonstration vehicles.
pub mod illustration;
/// Selection details for the plan, timetable and signal box.
pub mod inspector;
/// Construction stock and progress for the demonstration layout.
pub mod materials;
#[path = "../shared/native.rs"]
pub mod native;
/// Vehicle properties shared by the inspector and data sheet.
pub mod record;
/// Workspace titles, choices and diagram frames.
pub mod tasks;
/// Workspace navigation and gallery settings.
pub mod top;
/// Synthetic rolling stock for the offline gallery.
pub mod vehicle;

use std::error::Error;

use eframe::{App, Frame, NativeOptions};
use egui::{Ui, ViewportBuilder};
use flieder_egui::Density;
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
        desktop(directory, mode)?;
        actions(directory, mode)?;
        let mut host = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_context_setup(native::install)
            .build_ui_state(
                |ui, app: &mut Gallery| app.show(ui),
                Gallery::new(mode)?.with_density(Density::Touch),
            );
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

fn desktop(directory: &std::path::Path, mode: Mode) -> Result<(), Box<dyn Error>> {
    use egui_kittest::Harness;

    let pixels = egui::vec2(1920.0, 1080.0);
    for (percent, scale) in [(125, 1.25), (100, 1.0)] {
        let mut host = Harness::builder()
            .with_size(pixels / scale)
            .with_pixels_per_point(scale)
            .with_context_setup(native::install)
            .build_ui_state(|ui, app: &mut Gallery| app.show(ui), Gallery::new(mode)?);
        for task in 0..5 {
            host.state_mut().task = task;
            host.run();
            host.render()?
                .save(directory.join(format!("{}-{task}-1920-{percent}.png", mode.token_name())))?;
            if task == 3 && percent == 100 {
                for (view, name) in [(cards::View::Table, "table"), (cards::View::Sheet, "sheet")] {
                    host.state_mut().fleet.view = view;
                    host.run();
                    host.render()?.save(
                        directory.join(format!("{}-3-1920-100-{name}.png", mode.token_name())),
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn actions(directory: &std::path::Path, mode: Mode) -> Result<(), Box<dyn Error>> {
    use egui_kittest::Harness;
    use flieder_egui::design::Palette;
    use flieder_egui::segmented::PreviewState;
    use flieder_egui::{Action, Motion, ViewTheme, inputs};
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
mod workbench;

#[cfg(test)]
mod tests {
    use std::error::Error;

    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use flieder_egui::Density;
    use flieder_egui::design::Mode;

    use super::{Gallery, native};

    #[test]
    fn protected_buttons_match_the_active_action_height() -> Result<(), Box<dyn Error>> {
        for (density, height) in [
            (Density::Comfortable, 36.0),
            (Density::Compact, 32.0),
            (Density::Touch, 48.0),
        ] {
            let mut host = Harness::builder()
                .with_size([1536.0, 864.0])
                .with_pixels_per_point(1.25)
                .with_context_setup(native::install)
                .build_ui_state(
                    |ui, app: &mut Gallery| app.show(ui),
                    Gallery::new(Mode::Dark)?.with_density(density),
                );
            host.state_mut().task = 1;
            host.run();
            for label in ["Strom aus", "Not-Halt"] {
                let rect = host.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    (rect.height() - height).abs() < 0.5,
                    "{label} at {density:?} should be {height} points high, got {rect:?}"
                );
            }
            if density != Density::Compact {
                let pause = host.get_by_role_and_label(Role::Button, "Pause").rect();
                assert!(
                    (pause.height() - height).abs() < 0.5,
                    "Pause at {density:?}"
                );
            }
            for line in ["Lindenau", "Spur H0 · 1:87", "Simulation"] {
                assert!(host.output().shapes.iter().any(|clip| {
                    matches!(&clip.shape, egui::Shape::Text(text)
                        if text.galley.text() == line && clip.clip_rect.contains_rect(text.visual_bounding_rect()))
                }), "visible header line {line} at {density:?}");
            }
            host.get_by_role_and_label(Role::Button, "Not-Halt").click();
            host.run();
            assert!(host.state().paused, "simulated stop at {density:?}");
        }
        Ok(())
    }

    #[test]
    fn view_menu_requires_confirmed_touch() -> Result<(), Box<dyn Error>> {
        let mut host = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_context_setup(native::install)
            .build_ui_state(
                |ui, app: &mut Gallery| app.show(ui),
                Gallery::new(Mode::Dark)?,
            );
        host.state_mut().task = 1;
        host.run();
        for label in ["Strom aus", "Not-Halt", "Pause"] {
            assert_eq!(
                host.get_by_role_and_label(Role::Button, label)
                    .rect()
                    .height(),
                36.0
            );
        }
        host.get_by_role_and_label(Role::MenuItem, "Ansicht")
            .click();
        host.run();
        assert!(
            host.get_by_label("Touch-Bedienung")
                .accesskit_node()
                .is_disabled()
        );
        host.key_press(egui::Key::Escape);
        host.run();
        host.event(egui::Event::MouseMoved(egui::vec2(4.0, 1.0)));
        host.run();
        assert_eq!(host.get_by_label("Not-Halt").rect().height(), 36.0);
        super::workbench::tap(&mut host);
        for (touch, height) in [(true, 48.0), (false, 36.0), (true, 48.0)] {
            for label in ["Strom aus", "Not-Halt", "Pause"] {
                let rect = host.get_by_role_and_label(Role::Button, label).rect();
                assert!(
                    (rect.height() - height).abs() < 0.5,
                    "{label} at {height} points"
                );
            }
            host.get_by_role_and_label(Role::MenuItem, "Ansicht")
                .click();
            host.run();
            let toggle = host.get_by_role_and_label(Role::MenuItemCheckBox, "Touch-Bedienung");
            assert_eq!(
                toggle.accesskit_node().toggled(),
                Some(touch.into()),
                "input mode"
            );
            toggle.click_accesskit();
            host.run();
            assert_eq!(host.state().task, 1, "preserve the workspace");
            assert!(
                host.state().powered && !host.state().paused,
                "independent guard commands"
            );
        }
        Ok(())
    }

    #[test]
    fn diagram_captions_align_with_the_toolbar() -> Result<(), Box<dyn Error>> {
        let mut host = Harness::builder()
            .with_size([1536.0, 864.0])
            .with_pixels_per_point(1.25)
            .with_context_setup(native::install)
            .build_ui_state(
                |ui, app: &mut Gallery| app.show(ui),
                Gallery::new(Mode::Dark)?,
            );
        for task in [0, 1, 4] {
            host.state_mut().task = task;
            host.run();
            let plot = host.get_by_role(Role::Image).rect();
            let caption = host.output().shapes.iter().find_map(|clip| {
                if let egui::Shape::Text(text) = &clip.shape
                    && text.pos.y >= plot.bottom()
                    && text.pos.x < plot.right()
                {
                    return Some(text.pos.x - plot.left());
                }
                None
            });
            assert!(
                caption.is_some_and(|gap| (gap - 12.0).abs() < 1.0),
                "caption inset {caption:?} for task {task}"
            );
        }
        Ok(())
    }

    #[test]
    fn pause_resume_and_emergency_stop_are_independent() -> Result<(), Box<dyn Error>> {
        let mut host = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_context_setup(native::install)
            .build_ui_state(
                |ui, app: &mut Gallery| app.show(ui),
                Gallery::new(Mode::Dark)?.with_density(Density::Touch),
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
                Gallery::new(Mode::Dark)?.with_density(Density::Touch),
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
                        .build_ui_state(
                            |ui, app: &mut Gallery| app.show(ui),
                            Gallery::new(mode)?.with_density(Density::Touch),
                        );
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
