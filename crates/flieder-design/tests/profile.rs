//! Personal and team choices leave contrast under the user's control.

use flieder_design::{Density, Mode, Profile, Rgb};

#[test]
fn a_personal_profile_precedes_a_team_default_and_a_product_fallback() {
    let team = Profile::new(Rgb::TEAL, Density::Compact);
    let product = Profile::new(Rgb::ORANGE, Density::Touch);
    let personal = Profile::default();
    assert_eq!(Profile::resolve(None, None, product), product);
    assert_eq!(Profile::resolve(None, Some(team), product), team);
    assert_eq!(
        Profile::resolve(Some(personal), Some(team), product),
        personal
    );
    for mode in Mode::ALL {
        let palette = team.palette(mode);
        assert_eq!(palette.mode, mode);
        assert!(palette.on_accent.contrast(palette.accent_fill) >= mode.text_minimum());
    }
}
