//! The first result starts exactly where the host budgeted for the workspace heading.

use egui::accesskit::Role;
use egui::{Id, Rect, Style, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, Palette};
use flieder_egui::system::Settings;
use flieder_egui::{Action, Density, Motion, ViewTheme, workspace};

struct Labels {
    category: &'static str,
    title: &'static str,
    actions: &'static [&'static str],
}

const BROWSE: Labels = Labels {
    category: "Arbeitsbereich",
    title: "Durchsuchen",
    actions: &[],
};

const GERMAN: Labels = Labels {
    category: "Arbeitsbereich",
    title: "Änderungen an ausgewählten Einträgen vergleichen",
    actions: &[
        "Ausgewählte Einträge extrahieren …",
        "Angezeigte Einträge extrahieren …",
        "Alle Änderungen als Tabelle speichern …",
    ],
};

const ENGLISH: Labels = Labels {
    category: "Workspace",
    title: "Compare changes to the selected entries",
    actions: &[
        "Extract the selected entries…",
        "Extract all visible entries…",
        "Save all changes as a spreadsheet…",
    ],
};

fn draw(ui: &mut Ui, copy: &Labels, previous: &mut Option<f32>) {
    ui.label("The preview is limited to the first results.");
    let commands: Vec<_> = copy
        .actions
        .iter()
        .enumerate()
        .map(|(index, text)| Action::new(Id::unique(("result", index)), text))
        .collect();
    let before = ui.available_rect_before_wrap();
    let size = workspace::measure_headline(ui, copy.category, copy.title, &commands);
    assert_eq!(
        before,
        ui.available_rect_before_wrap(),
        "measurement does not advance the cursor"
    );
    if let Some(last) = previous.replace(size.height) {
        assert_eq!(size.height, last, "no change between frames");
    }
    workspace::body(ui, |ui| {
        let bounds = ui.available_rect_before_wrap();
        workspace::headline(ui, copy.category, copy.title, size.reserved, |ui| {
            let mut last = Rect::NOTHING;
            for command in commands {
                let rect = ui.add(command).rect;
                assert!(
                    bounds.expand(0.5).contains_rect(rect),
                    "{rect:?} in {bounds:?}"
                );
                assert!(!rect.intersects(last), "separate action targets");
                last = rect;
            }
        });
        let measured = size.height;
        let actual = ui.available_rect_before_wrap().top() - before.top();
        assert!(
            (actual - measured).abs() <= 0.5,
            "{} in {before:?}: expected {measured}, took {actual}",
            copy.title
        );
        ui.label("Results");
    });
}

#[test]
fn the_budget_includes_the_gutter_wrapping_and_gap_above_a_dense_list() -> Result<(), &'static str>
{
    for mode in Mode::ALL {
        let view = ViewTheme::new(Palette::brand(mode), Density::Comfortable, Motion::Reduced);
        for scale in [1.0, 1.5] {
            let settings = Settings::default()
                .with_text_scale(scale)
                .ok_or("text scale")?;
            let style = Style::default();
            #[cfg(feature = "noto-sans")]
            let style = {
                let mut baseline = style;
                flieder_egui::typography::apply(&mut baseline);
                baseline
            };
            let style = settings.style(&style, view);
            for copy in [&BROWSE, &GERMAN, &ENGLISH] {
                for width in [320.0, 460.0, 1280.0, 3440.0] {
                    let builder = Harness::builder();
                    #[cfg(feature = "noto-sans")]
                    let builder = builder.with_context_setup(|ctx| {
                        let mut fonts = egui::FontDefinitions::default();
                        flieder_egui::typography::install(&mut fonts);
                        ctx.set_fonts(fonts);
                    });
                    let height = if width < 460.0 { 1600.0 } else { 900.0 };
                    let mut host = builder
                        .with_size([width, height])
                        .with_pixels_per_point(scale)
                        .build_ui_state(
                            |ui, previous| {
                                ui.set_style(style.clone());
                                draw(ui, copy, previous);
                            },
                            None,
                        );
                    host.run_steps(3);
                    let results = host.get_by_label("Results").rect();
                    for name in copy.actions {
                        let button = host.get_by_role_and_label(Role::Button, name);
                        assert!(button.rect().bottom() < results.top(), "room before list");
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn the_host_can_keep_a_list_and_preview_visible_when_a_warning_appears() -> Result<(), &'static str>
{
    const VISIBLE_ROWS: f32 = 13.0;
    const PREVIEW_HEIGHT: f32 = 236.0;
    let list_and_preview = VISIBLE_ROWS.mul_add(Density::Comfortable.target(), PREVIEW_HEIGHT);
    let view = ViewTheme::new(
        Palette::brand(Mode::Dark),
        Density::Comfortable,
        Motion::Reduced,
    );
    for scale in [1.0, 1.5] {
        let settings = Settings::default()
            .with_text_scale(scale)
            .ok_or("text scale")?;
        let style = settings.style(&Style::default(), view);
        let mut host = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, warning: &mut bool| {
                    ui.set_style(style.clone());
                    if *warning {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(0, 40))
                            .show(ui, |ui| {
                                ui.label("Some entries cannot be previewed.");
                            });
                    }
                    let size = workspace::measure_headline(ui, BROWSE.category, BROWSE.title, &[]);
                    let show_title = ui.available_height() >= size.height + list_and_preview;
                    workspace::body(ui, |ui| {
                        if show_title {
                            workspace::headline(
                                ui,
                                BROWSE.category,
                                BROWSE.title,
                                size.reserved,
                                |_| {},
                            );
                        }
                        let (_, content) =
                            ui.allocate_space(egui::vec2(ui.available_width(), list_and_preview));
                        assert!(
                            ui.clip_rect().contains_rect(content),
                            "visible rows and preview"
                        );
                    });
                },
                false,
            );
        for warning in [false, true, false] {
            *host.state_mut() = warning;
            host.run();
            assert_eq!(
                host.query_by_label(BROWSE.title).is_some(),
                !warning,
                "title budget at {scale}"
            );
        }
    }
    Ok(())
}
