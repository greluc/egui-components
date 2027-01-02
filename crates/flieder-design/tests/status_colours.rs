//! Minimum Oklab separation between error and success inks.

use flieder_design::{Mode, Palette, Rgb};

#[test]
fn error_and_success_stay_distinct_in_every_built_in_palette() {
    const MINIMUM_DISTANCE: f64 = 0.18;

    for mode in Mode::ALL {
        for (name, palette) in [
            ("personal", Palette::new(mode, Rgb::VIOLET)),
            ("brand", Palette::brand(mode)),
        ] {
            let Palette { error, success, .. } = palette;
            let distance = oklab_distance(linear_rgb(error), linear_rgb(success));
            assert!(
                distance >= MINIMUM_DISTANCE,
                "{name} {mode:?} {error:?} to {success:?} is {distance} in Oklab, below {MINIMUM_DISTANCE}"
            );
        }
    }
}

#[test]
fn neutral_dark_contrast_separates_success_from_both_alerts() {
    for seed in [Rgb::SKY, Rgb::VIOLET, Rgb::ORANGE, Rgb::TEAL] {
        let p = Palette::new(Mode::DarkContrast, seed);
        assert_eq!(p.error, Rgb::new(0xff, 0xc2, 0xdf), "error for {seed:?}");
        assert_eq!(
            p.success,
            Rgb::new(0xba, 0xff, 0x00),
            "success for {seed:?}"
        );
        assert_eq!(
            p.warning,
            Rgb::new(0xff, 0xee, 0xa6),
            "warning for {seed:?}"
        );
        assert_eq!(p.validate(), Ok(()), "status contrast for {seed:?}");
    }
}

#[test]
fn the_light_marker_pairs_coral_with_black_only_for_neutral_errors() -> Result<(), &'static str> {
    for mode in Mode::ALL {
        let branded = Palette::brand(mode);
        assert!(branded.error_marker().is_none(), "brand in {mode:?}");
        let mut p = Palette::new(mode, Rgb::TEAL);
        if mode == Mode::LightContrast {
            let pair = p.error_marker().ok_or("neutral correction marker")?;
            assert_eq!(pair.ink, Rgb::new(0xff, 0x8c, 0x80), "cross and badge ink");
            assert_eq!(pair.fill, Rgb::BLACK, "backing surface");
            assert!(pair.ink.contrast(pair.fill) >= 7.0, "marker contrast");
            assert_eq!(p.error, Rgb::new(0x70, 0, 0x1e), "free text");
            assert_eq!(p.success, Rgb::new(0, 0x3c, 0x2b), "emerald");
            p.error = branded.error;
            assert!(p.error_marker().is_none(), "host override wins");
        } else {
            assert!(p.error_marker().is_none(), "ordinary ink in {mode:?}");
        }
    }
    Ok(())
}

#[test]
fn contrast_markers_remain_distinct_in_red_green_simulations() -> Result<(), &'static str> {
    // Machado et al., full severity in linear sRGB, doi:10.1109/TVCG.2009.113.
    const PROTAN: [[f64; 3]; 3] = [
        [0.152_286, 1.052_583, -0.204_868],
        [0.114_503, 0.786_281, 0.099_216],
        [-0.003_882, -0.048_116, 1.051_998],
    ];
    const DEUTAN: [[f64; 3]; 3] = [
        [0.367_322, 0.860_646, -0.227_968],
        [0.280_085, 0.672_501, 0.047_413],
        [-0.011_820, 0.042_940, 0.968_881],
    ];
    let dark = Palette::new(Mode::DarkContrast, Rgb::VIOLET);
    let light = Palette::new(Mode::LightContrast, Rgb::VIOLET);
    let marker = light.error_marker().ok_or("light contrast error marker")?;
    for matrix in [PROTAN, DEUTAN] {
        let simulate = |ink| {
            let rgb = linear_rgb(ink);
            matrix.map(|row| dot(row, rgb).clamp(0.0, 1.0))
        };
        let distance = |a, b| oklab_distance(simulate(a), simulate(b));
        assert!(
            distance(dark.error, dark.success) >= 0.18,
            "dark status inks"
        );
        assert!(
            distance(dark.success, dark.warning) >= 0.09,
            "green and yellow"
        );
        for other in [light.success, light.warning, light.accent] {
            assert!(
                distance(marker.ink, other) >= 0.18,
                "coral against {other:?}"
            );
        }
        let luminance = |ink| dot([0.2126, 0.7152, 0.0722], simulate(ink));
        let ratio = (luminance(marker.ink) + 0.05) / (luminance(marker.fill) + 0.05);
        assert!(ratio >= 7.0, "backed label contrast is {ratio}");
    }
    Ok(())
}

fn linear_rgb(colour: Rgb) -> [f64; 3] {
    [colour.red, colour.green, colour.blue].map(linear)
}

fn oklab_distance(first: [f64; 3], second: [f64; 3]) -> f64 {
    let [lightness, a, b] = oklab(first);
    let [other_lightness, other_a, other_b] = oklab(second);
    (lightness - other_lightness)
        .hypot(a - other_a)
        .hypot(b - other_b)
}

fn oklab(rgb: [f64; 3]) -> [f64; 3] {
    // Ottosson's D65 matrices for linear sRGB, https://bottosson.github.io/posts/oklab/.
    const RGB_TO_LMS: [[f64; 3]; 3] = [
        [0.412_221_470_8, 0.536_332_536_3, 0.051_445_992_9],
        [0.211_903_498_2, 0.680_699_545_1, 0.107_396_956_6],
        [0.088_302_461_9, 0.281_718_837_6, 0.629_978_700_5],
    ];
    const ROOT_LMS_TO_OKLAB: [[f64; 3]; 3] = [
        [0.210_454_255_3, 0.793_617_785_0, -0.004_072_046_8],
        [1.977_998_495_1, -2.428_592_205_0, 0.450_593_709_9],
        [0.025_904_037_1, 0.782_771_766_2, -0.808_675_766_0],
    ];

    let roots = RGB_TO_LMS.map(|row| dot(row, rgb).cbrt());
    ROOT_LMS_TO_OKLAB.map(|row| dot(row, roots))
}

fn dot([x, y, z]: [f64; 3], [first, second, third]: [f64; 3]) -> f64 {
    x.mul_add(first, y.mul_add(second, z * third))
}

fn linear(channel: u8) -> f64 {
    let value = f64::from(channel) / f64::from(u8::MAX);
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}
