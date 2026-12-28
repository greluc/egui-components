//! Verify named and custom themes through the public design API.

use flieder_design::{Density, Message, Mode, Profile, Rgb, Theme};

#[test]
fn built_in_themes_have_stable_keys_and_localisable_names() {
    assert_eq!(Theme::default(), Theme::Violet);
    assert_eq!(
        Theme::BUILT_INS.map(Theme::id),
        ["violet", "sky", "teal", "orange"]
    );
    assert_eq!(
        Theme::BUILT_INS.map(Theme::label),
        [
            Message::Violet,
            Message::Sky,
            Message::Teal,
            Message::Orange
        ]
    );
    assert_eq!(
        Theme::BUILT_INS.map(Theme::accent),
        [Rgb::VIOLET, Rgb::SKY, Rgb::TEAL, Rgb::ORANGE]
    );
    assert_eq!(
        Theme::default().profile(Density::default()),
        Profile::default()
    );
}

#[test]
fn each_theme_uses_the_same_seed_across_all_modes() {
    let custom = Theme::Custom(Rgb::new(72, 33, 99));
    for theme in Theme::BUILT_INS.into_iter().chain([custom]) {
        let profile = theme.profile(Density::Compact);
        assert_eq!(profile.density, Density::Compact);
        assert_eq!(profile.accent, theme.accent());
        for mode in Mode::ALL {
            let palette = profile.palette(mode);
            assert_eq!(palette.mode, mode);
            assert!(
                palette.accent_fill.contrast(palette.on_accent) >= mode.text_minimum(),
                "primary action for {theme:?} in {mode:?}"
            );
        }
    }
}

#[test]
fn custom_team_colour_survives_resolution_until_a_personal_choice_replaces_it() {
    let colour = Rgb::new(121, 78, 136);
    let custom = Theme::Custom(colour);
    assert_eq!(custom.id(), "custom");
    assert_eq!(custom.label(), Message::Custom);
    assert_ne!(custom, Theme::Custom(Rgb::VIOLET));
    let team = custom.profile(Density::Touch);
    let product = Profile::default();
    let inherited = Profile::resolve(None, Some(team), product);
    assert_eq!(inherited.accent, colour);
    assert_eq!(inherited.density, Density::Touch);
    let personal = Theme::Sky.profile(Density::Compact);
    assert_eq!(
        Profile::resolve(Some(personal), Some(team), product),
        personal
    );
}
