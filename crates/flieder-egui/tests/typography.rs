//! Verify installation of the optional UI typeface without changing host fallback order.
#![cfg(feature = "noto-sans")]

use egui::{FontDefinitions, FontFamily, Id, Style, TextStyle};
use egui_kittest::Harness;
use flieder_egui::design::{Message, Mode, Preference, Profile};
use flieder_egui::{Motion, appearance, mode_picker, typography};

#[test]
fn the_host_can_show_the_licence_and_style_custom_text() {
    assert_eq!(
        typography::LICENCE,
        include_str!("../assets/noto-sans/OFL.txt"),
        "show the complete bundled licence"
    );
    let mut fonts = FontDefinitions::default();
    typography::install(&mut fonts);
    for face in [typography::REGULAR, typography::SEMIBOLD] {
        assert!(fonts.font_data.contains_key(face), "{face} is registered");
    }
}

#[test]
fn registration_is_idempotent_and_preserves_other_families() {
    let mut fonts = FontDefinitions::default();
    let mut style = Style::default();
    let original = fonts.clone();
    typography::install(&mut fonts);
    typography::apply(&mut style);
    let first = fonts.clone();
    typography::install(&mut fonts);
    assert_eq!(first, fonts, "install the UI fonts only once");
    assert_eq!(
        fonts.families.get(&FontFamily::Monospace),
        original.families.get(&FontFamily::Monospace),
        "keep the host's fixed-width fonts"
    );
    for (role, face) in [
        (TextStyle::Body, "Noto Sans Regular"),
        (TextStyle::Heading, "Noto Sans SemiBold"),
    ] {
        let font = role.resolve(&style);
        let mut names = fonts.families.get(&font.family).into_iter().flatten();
        assert_eq!(
            names.next().map(String::as_str),
            Some(face),
            "primary face for {role:?}"
        );
        let fallback = original
            .families
            .get(&FontFamily::Proportional)
            .into_iter()
            .flatten();
        assert!(names.eq(fallback), "fallback order for {role:?}");
    }
}

#[test]
fn the_mode_picker_reflows_with_bundled_type_and_translations() {
    use egui_kittest::kittest::Queryable;

    for mode in Mode::ALL {
        for language in ["de-DE", "en-GB"] {
            for scale in [1.5, 2.0] {
                let profile = Profile::default();
                let mut choice = Preference::Fixed(mode);
                let ui = Harness::builder()
                    .with_size(egui::vec2(320.0, 480.0))
                    .with_pixels_per_point(scale)
                    .with_context_setup(move |ctx| {
                        let mut fonts = FontDefinitions::default();
                        typography::install(&mut fonts);
                        ctx.set_fonts(fonts);
                        ctx.global_style_mut(|style| {
                            typography::apply(style);
                            appearance::apply(style, &profile.palette(mode));
                            appearance::layout(style, profile.density, Motion::Reduced);
                        });
                    })
                    .build_ui(|ui| {
                        mode_picker::show(ui, Id::unique("picker"), &mut choice, |key| {
                            key.resolve(language, None)
                        });
                    });
                for key in [
                    Message::System,
                    Message::Dark,
                    Message::Light,
                    Message::DarkContrast,
                    Message::LightContrast,
                ] {
                    let bounds = ui.get_by_label(key.resolve(language, None)).rect();
                    assert!(
                        bounds.right() <= 320.0 && bounds.bottom() <= 480.0,
                        "{key:?} {bounds:?} at {scale} in {language} with {mode:?}"
                    );
                }
            }
        }
    }
}
