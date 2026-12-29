//! Host-owned faces and fallback order with or without the bundled data.

use std::error::Error;
use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, Style, TextStyle};
use flieder_egui::typography;

#[test]
fn existing_faces_can_supply_the_shared_scale_without_an_extra_copy() -> Result<(), Box<dyn Error>>
{
    let mut fonts = FontDefinitions::default();
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .ok_or("proportional family")?
        .clone();
    let fixed = fonts
        .families
        .get(&FontFamily::Monospace)
        .ok_or("monospace family")?
        .clone();
    let regular = Arc::new(FontData::from_static(include_bytes!(
        "../assets/noto-sans/NotoSans-Regular.ttf"
    )));
    fonts.font_data.insert("Body".into(), Arc::clone(&regular));
    let before = fonts.clone();
    assert!(
        typography::install_host(&mut fonts, "Body", "Title").is_err(),
        "missing heading face"
    );
    assert_eq!(
        fonts, before,
        "invalid registration leaves definitions unchanged"
    );
    let title = Arc::new(FontData::from_static(include_bytes!(
        "../assets/noto-sans/NotoSans-SemiBold.ttf"
    )));
    fonts.font_data.insert("Title".into(), Arc::clone(&title));
    let count = fonts.font_data.len();
    let mut style = Style::default();
    for _ in 0..2 {
        typography::install_host(&mut fonts, "Body", "Title")?;
        typography::apply(&mut style);
        assert_eq!(fonts.font_data.len(), count, "reuse the installed data");
        assert_eq!(
            fonts.families.get(&FontFamily::Monospace),
            Some(&fixed),
            "host data family"
        );
        for (role, name, data, size) in [
            (TextStyle::Body, "Body", &regular, 14.0),
            (TextStyle::Heading, "Title", &title, 20.0),
        ] {
            let font = role.resolve(&style);
            assert!(
                (font.size - size).abs() < f32::EPSILON,
                "scale for {role:?}"
            );
            let family = fonts.families.get(&font.family).ok_or("family")?;
            let (first, rest) = family.split_first().ok_or("empty family")?;
            assert_eq!(first, name, "{role:?} host face");
            assert!(
                Arc::ptr_eq(data, fonts.font_data.get(first).ok_or("missing host data")?),
                "face reused"
            );
            assert_eq!(rest, fallback, "{role:?} fallback order");
        }
    }
    Ok(())
}
