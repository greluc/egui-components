//! Rendered selection pairs on active toggles.

use egui::accesskit::Toggled;
use egui::{Color32, Id, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{ControlColours, Focus, Mode, Palette, Rgb, Selection};
use flieder_egui::system::{ColourPair, ForcedColours, Settings};
use flieder_egui::{Action, Density, Motion, ViewTheme, appearance};

const LABEL: &str = "Inspect";

fn check_pair(host: &Harness<'_, Option<Color32>>, pair: ColourPair) -> Result<(), &'static str> {
    let toggle = host.get_by_label(LABEL);
    assert_eq!(
        toggle.accesskit_node().toggled(),
        Some(Toggled::True),
        "selected toggle"
    );
    let centre = toggle.rect().center();
    let shapes = &host.output().shapes;
    let fill = shapes
        .iter()
        .rev()
        .find_map(|clip| {
            let Shape::Rect(frame) = &clip.shape else {
                return None;
            };
            (frame.rect.contains(centre) && frame.fill.a() > 0).then_some(frame.fill)
        })
        .ok_or("missing toggle fill")?;
    assert_eq!(fill, appearance::colour(pair.fill), "selected surface");
    let text = shapes
        .iter()
        .find_map(|clip| {
            let Shape::Text(text) = &clip.shape else {
                return None;
            };
            (text.galley.text() == LABEL).then_some(text)
        })
        .ok_or("missing toggle caption")?;
    let mut vertices = text
        .galley
        .rows
        .iter()
        .flat_map(|row| &row.visuals.mesh.vertices)
        .peekable();
    assert!(vertices.peek().is_some(), "painted glyphs");
    for vertex in vertices {
        let ink = if vertex.color == Color32::PLACEHOLDER {
            text.fallback_color
        } else {
            vertex.color
        };
        assert_eq!(
            text.override_text_color.unwrap_or(ink),
            appearance::colour(pair.ink),
            "selected ink on {fill:?}"
        );
    }
    Ok(())
}

fn exercise(view: ViewTheme, pair: ColourPair) -> Result<(), &'static str> {
    let mode = view.palette.mode;
    assert!(
        pair.ink.contrast(pair.fill) >= mode.text_minimum(),
        "legible toggle in {mode:?}"
    );
    let mut host = Harness::new_ui_state(
        |ui, parent_ink: &mut Option<Color32>| {
            view.scope(ui, Id::unique("view"), |ui| {
                ui.visuals_mut().override_text_color = *parent_ink;
                ui.add(Action::toggle(Id::unique("inspect"), LABEL, true));
            });
        },
        None,
    );
    check_pair(&host, pair)?;
    *host.state_mut() = Some(appearance::colour(view.palette.text));
    host.run();
    check_pair(&host, pair)?;
    host.get_by_label(LABEL).focus();
    host.run();
    check_pair(&host, pair)?;
    host.get_by_label(LABEL).hover();
    host.run();
    check_pair(&host, pair)
}

#[test]
fn brand_and_personal_toggles_keep_their_contrasting_ink() -> Result<(), &'static str> {
    for mode in Mode::ALL {
        for palette in [Palette::brand(mode), Palette::new(mode, Rgb::ORANGE)] {
            let pair = ColourPair::new(palette.accent, palette.control);
            exercise(
                ViewTheme::new(palette, Density::Comfortable, Motion::Reduced),
                pair,
            )?;
        }
    }
    Ok(())
}

#[test]
fn a_personal_pack_can_select_a_different_pair_from_text_editors() -> Result<(), &'static str> {
    let palette = Palette::new(Mode::Light, Rgb::TEAL);
    let controls = ControlColours::new(
        palette.accent,
        palette.border,
        Focus::new(Rgb::BLACK, Rgb::WHITE),
        Selection::new(Rgb::AUBERGINE, Rgb::WHITE, Rgb::BLACK),
    );
    let view = ViewTheme::new(palette, Density::Compact, Motion::Reduced).with_controls(controls);
    exercise(view, ColourPair::new(Rgb::AUBERGINE, Rgb::WHITE))
}

#[test]
fn forced_toggles_keep_the_system_highlight_pair() -> Result<(), &'static str> {
    let saved = ViewTheme::new(
        Palette::new(Mode::Dark, Rgb::TEAL),
        Density::Touch,
        Motion::Reduced,
    );
    for (paper, ink, fill) in [
        (Rgb::BLACK, Rgb::WHITE, Rgb::new(255, 255, 0)),
        (Rgb::WHITE, Rgb::BLACK, Rgb::new(0, 0, 128)),
    ] {
        let system = ForcedColours {
            window: ColourPair::new(paper, ink),
            button: ColourPair::new(paper, ink),
            highlight: ColourPair::new(fill, paper),
            hotlight: ink,
        };
        let forced = Settings::default()
            .with_forced_colours(system)
            .resolve(saved);
        exercise(forced, system.highlight)?;
    }
    Ok(())
}
