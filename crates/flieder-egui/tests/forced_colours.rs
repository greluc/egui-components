//! Native contrast roles, independent of the saved profile and viewport.

use egui::text::{CCursor, CCursorRange};
use egui::{Color32, Id, Popup, Shape, Style, TextEdit, TextStyle, ViewportId};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::system::{ColourPair, ForcedColours, Settings};
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance, dialog, selection};

const fn report(dark: bool) -> ForcedColours {
    let (a, b) = if dark { (0, 255) } else { (255, 0) };
    ForcedColours {
        window: ColourPair::new(Rgb::new(a, a, a), Rgb::new(b, b, b)),
        button: ColourPair::new(Rgb::new(a, a, 96), Rgb::new(b, b, 40)),
        highlight: ColourPair::new(Rgb::new(0, b, b), Rgb::new(a, a, 60)),
        hotlight: Rgb::new(b, 127, b),
    }
}

#[test]
fn contrast_pairs_survive_system_switches_without_mutating_the_profile() -> Result<(), &'static str>
{
    for mode in Mode::ALL {
        let mut personal = Palette::brand(mode);
        personal.accent = Rgb::new(99, 120, 209);
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            let theme = ViewTheme::new(personal, density, Motion::Standard);
            let base = Style::default();
            let normal = Settings::default()
                .with_text_scale(1.5)
                .ok_or("text scale")?;
            let saved = normal.style(&base, theme);
            for dark in [true, false] {
                let report = report(dark);
                let forced = normal
                    .with_motion(Motion::Reduced)
                    .with_forced_colours(report);
                let view = forced.resolve(theme);
                assert!(view.palette.mode.is_contrast(), "enhanced outline");
                assert_eq!(view.palette.mode.is_dark(), dark);
                let style = forced.style(&base, theme);
                let v = &style.visuals;
                let rgb = appearance::colour;
                assert_eq!(v.window_fill, rgb(report.window.fill));
                assert_eq!(v.text_color(), rgb(report.window.ink));
                assert_eq!(v.text_edit_bg_color(), rgb(report.window.fill));
                assert_eq!(v.hyperlink_color, rgb(report.hotlight));
                for widget in [
                    v.widgets.inactive,
                    v.widgets.hovered,
                    v.widgets.active,
                    v.widgets.open,
                ] {
                    assert_eq!(widget.bg_fill, rgb(report.button.fill));
                    assert_eq!(widget.text_color(), rgb(report.button.ink));
                }
                assert_eq!(v.selection.bg_fill, rgb(report.highlight.fill));
                assert_eq!(v.selection.stroke.color, rgb(report.highlight.ink));
                assert_eq!(v.table_selected_row_fill(), rgb(report.highlight.fill));
                assert_eq!(
                    style.text_styles.get(&TextStyle::Body),
                    saved.text_styles.get(&TextStyle::Body)
                );
                assert_eq!(style.spacing.interact_size, saved.spacing.interact_size);
                assert_eq!(view.motion, Motion::Reduced);
                assert_eq!(normal.style(&base, theme).visuals, saved.visuals);
            }
        }
    }
    Ok(())
}

fn has_ink(shape: &Shape, label: &str, expected: Rgb) -> bool {
    let Shape::Text(text) = shape else {
        return false;
    };
    text.galley.text() == label
        && text.galley.rows.iter().any(|row| {
            row.visuals.mesh.vertices.iter().any(|vertex| {
                let actual = if vertex.color == Color32::PLACEHOLDER {
                    text.fallback_color
                } else {
                    vertex.color
                };
                text.override_text_color.unwrap_or(actual) == appearance::colour(expected)
            })
        })
}

#[test]
fn the_actual_glyphs_use_separate_system_pairs() {
    for colours in [report(true), report(false)] {
        let saved = ViewTheme::new(Palette::default(), Density::Comfortable, Motion::Reduced);
        let theme = Settings::default()
            .with_forced_colours(colours)
            .resolve(saved);
        let mut content = String::from("Field");
        let mut host = Harness::builder()
            .with_context_setup(appearance::install)
            .build_ui(|ui| {
                let id = Id::unique("paint");
                theme.scope(ui, id, |ui| {
                    ui.label("Paragraph");
                    ui.add(Action::link(id.with(1), "Manual"));
                    ui.add(Action::primary(id.with(2), "Primary", &saved.palette));
                    ui.add_enabled(false, Action::new(id.with(3), "Inactive"));
                    selection::row(ui, id.with(4), true, |ui| {
                        ui.label("Row");
                    });
                    let label = ui.label("Title");
                    let mut field = TextEdit::singleline(&mut content).show(ui);
                    let response = field.response.response.labelled_by(label.id);
                    response.request_focus();
                    field
                        .state
                        .cursor
                        .set_char_range(Some(CCursorRange::two(CCursor::new(0), CCursor::new(2))));
                    field.state.store(ui.ctx(), response.id);
                });
            });
        host.run();
        for (caption, ink) in [
            ("Paragraph", colours.window.ink),
            ("Manual", colours.hotlight),
            ("Primary", colours.button.ink),
            ("Inactive", colours.button.ink),
            ("Row", colours.highlight.ink),
            ("Field", colours.window.ink),
            ("Field", colours.highlight.ink),
            ("Field", colours.highlight.fill),
        ] {
            assert!(
                host.output()
                    .shapes
                    .iter()
                    .any(|s| has_ink(&s.shape, caption, ink)),
                "{caption} missing {ink:?}"
            );
        }
        assert!(
            host.output().shapes.iter().any(|s| matches!(&s.shape,
                Shape::Rect(field) if field.fill == appearance::colour(colours.window.fill)
                && field.stroke.color == appearance::colour(colours.highlight.fill)
            )),
            "focus is separate from the selection foreground"
        );
    }
}

#[test]
fn a_live_dialog_and_popup_follow_the_parent_report() {
    let saved = ViewTheme::new(Palette::default(), Density::Comfortable, Motion::Reduced);
    let mut host = Harness::builder().build_ui_state(
        |ui, settings: &mut Settings| {
            let view = settings.resolve(saved);
            view.scope(ui, Id::unique("surface"), |ui| {
                let opener = ui.add(Action::new(Id::unique("open"), "Open"));
                let popup = view.popup(Popup::from_response(&opener), |ui| {
                    ui.visuals().hyperlink_color
                });
                assert_eq!(
                    popup.map(|inner| inner.inner),
                    Some(ui.visuals().hyperlink_color)
                );
                let _open = dialog::preview(ui, &opener, true, "Preview", "Close", |ui| {
                    ui.label("Information");
                });
            });
        },
        Settings::default(),
    );
    host.run();
    let close = host.get_by_label("Close").accesskit_node().id();
    for report in [Some(report(true)), Some(report(false)), None] {
        let settings = report.map_or_else(Settings::default, |c| {
            Settings::default().with_forced_colours(c)
        });
        *host.state_mut() = settings;
        host.run();
        let control = host.get_by_label("Close");
        assert_eq!(control.accesskit_node().id(), close);
        assert!(control.is_focused(), "dismiss keeps focus");
        let ink = settings.resolve(saved).palette.text;
        assert!(
            host.output()
                .shapes
                .iter()
                .any(|s| has_ink(&s.shape, "Information", ink)),
            "dialog ink"
        );
    }
}

#[test]
fn changing_reports_in_each_view_keeps_focus_and_row_selection() {
    let theme = ViewTheme::new(Palette::default(), Density::Comfortable, Motion::Standard);
    for viewport in [ViewportId::ROOT, ViewportId::from_hash_of("tools")] {
        let mut host = Harness::builder().build_ui_state(
            |ui, settings: &mut Settings| {
                let view = settings.resolve(theme);
                view.scope(ui, Id::unique("view"), |ui| {
                    ui.add(Action::new(Id::unique("save"), "Save"));
                    selection::row(ui, Id::unique("row"), true, |ui| {
                        if let Some(colours) = settings.forced_colours() {
                            assert_eq!(
                                ui.visuals().text_color(),
                                appearance::colour(colours.highlight.ink)
                            );
                        }
                        ui.label("Selected");
                    });
                });
            },
            Settings::default(),
        );
        host.input_mut().viewports.entry(viewport).or_default();
        host.input_mut().viewport_id = viewport;
        host.run();
        host.get_by_label("Save").focus();
        host.run();
        let id = host.get_by_label("Save").accesskit_node().id();
        for next in [
            Settings::default().with_forced_colours(report(true)),
            Settings::default().with_forced_colours(report(false)),
            Settings::default(),
        ] {
            let ctx = host.ctx.clone();
            host.state_mut().update(&ctx, viewport, Some(next));
            assert!(ctx.has_requested_repaint_for(&viewport), "viewport woken");
            host.run();
            let save = host.get_by_label("Save");
            assert_eq!(save.accesskit_node().id(), id);
            assert!(save.is_focused(), "stable focus");
        }
    }
}
