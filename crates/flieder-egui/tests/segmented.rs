//! Shared segment geometry and activation through public UI events.

use egui::accesskit::{Role, Toggled};
use egui::{Id, Key, Shape, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Capabilities, DensityPreference, Mode};
use flieder_egui::segmented::{self, Kind, Segment};
use flieder_egui::{Density, Motion, appearance};

struct Choice {
    density: Density,
    selected: u8,
    changes: Vec<u8>,
}

fn choose(ui: &mut Ui, choice: &mut Choice) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Dark, choice.density, Motion::Reduced);
    if let Some(key) = segmented::show(
        ui,
        Id::unique("level"),
        "Level",
        Kind::Numbers,
        choice.selected,
        &[
            Segment::new(0, "0"),
            Segment::new(1, "1").disabled(),
            Segment::new(2, "2"),
            Segment::new(3, "3"),
        ],
    ) {
        choice.changes.push(key);
        choice.selected = key;
    }
    ui.button("Done").on_hover_text("Continue");
}

fn levels(scale: f32) -> Harness<'static, Choice> {
    let builder = Harness::builder().with_pixels_per_point(scale);
    #[cfg(feature = "noto-sans")]
    let builder = builder.with_context_setup(|ctx| {
        use flieder_egui::typography;

        let mut fonts = egui::FontDefinitions::default();
        typography::install(&mut fonts);
        ctx.set_fonts(fonts);
        ctx.all_styles_mut(typography::apply);
    });
    builder.build_ui_state(
        choose,
        Choice {
            density: DensityPreference::Compact.resolve(Capabilities::Hybrid, Density::Comfortable),
            selected: 2,
            changes: Vec::new(),
        },
    )
}

#[test]
fn the_numeric_group_has_centred_digits_and_exact_shared_boundaries() {
    for scale in [1.0, 1.5, 2.0] {
        let mut host = levels(scale);
        for (density, extent) in [
            (Density::Compact, 28.0),
            (Density::Comfortable, 36.0),
            (Density::Touch, 48.0),
        ] {
            host.state_mut().density = density;
            host.run();
            let mut last: Option<f32> = None;
            for digit in ["0", "1", "2", "3"] {
                let item = host.get_by_role_and_label(Role::RadioButton, digit);
                let bounds = item.rect();
                assert_eq!(
                    bounds.size() * scale,
                    egui::Vec2::splat(extent * scale),
                    "{digit} at {density:?} {scale}"
                );
                if let Some(edge) = last {
                    assert!(
                        (bounds.left() - edge).abs() < f32::EPSILON,
                        "no gap or overlap"
                    );
                }
                last = Some(bounds.right());
                let face = if density == Density::Comfortable {
                    32.0
                } else {
                    extent
                };
                assert!(
                    host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                        Shape::Rect(frame) if frame.rect.size() == egui::Vec2::splat(face)
                           && frame.rect.center().distance(bounds.center()) <= 0.01
                    )),
                    "{digit} visible square of {face} within {bounds:?}"
                );
                assert!(host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                    Shape::Text(text) if text.galley.text() == digit
                       && (text.pos + text.galley.rect.center().to_vec2()).distance(bounds.center()) <= 0.01
                )), "{digit} centred in {bounds:?}");
            }
        }
    }
}

#[test]
fn all_numbers_expand_for_the_widest_value_in_a_narrow_group() {
    for longest in ["2000", "12345678901234567890"] {
        let host = Harness::builder()
            .with_size(egui::vec2(180.0, 620.0))
            .build_ui(move |ui| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::DarkContrast,
                    Density::Compact,
                    Motion::Reduced,
                );
                ui.style_mut().override_font_id = Some(egui::FontId::proportional(26.0));
                let _choice = segmented::show(
                    ui,
                    Id::unique("levels"),
                    "Levels",
                    Kind::Numbers,
                    1,
                    &[
                        Segment::new(1, "1"),
                        Segment::new(2, longest),
                        Segment::new(3, "30"),
                    ],
                );
            });
        let first = host.get_by_label("1").rect();
        assert!(first.width() > 48.0, "room for the largest label");
        for label in [longest, "30"] {
            let bounds = host.get_by_label(label).rect();
            assert_eq!(bounds.size(), first.size(), "equal dimensions for {label}");
            assert!(bounds.right() <= 180.0, "keep all digits inside the view");
            assert!(
                host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                    Shape::Text(text) if text.galley.text() == label && !text.galley.elided
                        && bounds.contains_rect(text.galley.rect.translate(text.pos.to_vec2()))
                )),
                "show the complete number {label} in {bounds:?}"
            );
        }
    }
}

#[test]
fn focus_survives_language_density_and_scale_changes_on_a_short_screen() {
    use egui::{ScrollArea, TextStyle};

    let long = "Zur sofortigen Veröffentlichung bereit";
    let short = "Ready";
    let mut host = Harness::builder()
        .with_size(egui::vec2(310.0, 160.0))
        .build_ui_state(
            |ui, german: &mut bool| {
                let density = if *german {
                    Density::Touch
                } else {
                    Density::Compact
                };
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::LightContrast,
                    density,
                    Motion::Reduced,
                );
                let size = if *german { 28.0 } else { 14.0 };
                ui.style_mut()
                    .text_styles
                    .insert(TextStyle::Button, egui::FontId::proportional(size));
                ScrollArea::vertical().show(ui, |ui| {
                    let _choice = segmented::show(
                        ui,
                        Id::unique("status"),
                        "Status",
                        Kind::Text,
                        2,
                        &[
                            Segment::new(0, "Files awaiting a complete review").with_count("421"),
                            Segment::new(1, "Under review").with_count("5"),
                            Segment::new(2, if *german { long } else { short }),
                        ],
                    );
                });
            },
            false,
        );
    host.key_press(Key::Tab);
    host.run();
    let id = host.get_by_label(short).accesskit_node().id();
    *host.state_mut() = true;
    host.set_pixels_per_point(2.0);
    host.step();
    host.set_size(egui::vec2(310.0, 160.0));
    host.run();
    let selected = host.get_by_label(long);
    assert!(selected.is_focused(), "translated option retains focus");
    assert_eq!(
        selected.accesskit_node().id(),
        id,
        "role identity preserved"
    );
    assert_eq!(
        selected.accesskit_node().toggled(),
        Some(Toggled::True),
        "selection remains visible"
    );
    let bounds = selected.rect();
    let view = host.ctx.content_rect();
    assert!(
        view.contains_rect(bounds),
        "wrapped focus {bounds:?} in the viewport {view:?}"
    );
}

#[test]
fn a_group_is_one_tab_stop_and_arrows_skip_unavailable_options() {
    let mut host = levels(1.0);
    host.get_by_role_and_label(Role::RadioGroup, "Level");
    assert!(
        host.get_by_label("1").accesskit_node().is_disabled(),
        "disabled choice"
    );
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_label("2").is_focused(),
        "tab starts on the selected item"
    );
    host.key_press(Key::ArrowLeft);
    host.run();
    assert!(host.get_by_label("0").is_focused(), "skip disabled item");
    assert_eq!(
        host.get_by_label("2").accesskit_node().toggled(),
        Some(Toggled::True),
        "selection and focus independent"
    );
    host.key_press(Key::Space);
    host.run();
    assert_eq!(host.state().changes, [0], "one keyboard event");
    host.key_press(Key::Enter);
    host.run();
    assert_eq!(host.state().changes, [0], "reselecting is a no-op");
    host.key_press(Key::Tab);
    host.run();
    assert!(
        host.get_by_label("Done").is_focused(),
        "tab leaves the group"
    );
}
