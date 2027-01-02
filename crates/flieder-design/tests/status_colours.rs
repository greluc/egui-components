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
            let distance = oklab_distance(error, success);
            assert!(
                distance >= MINIMUM_DISTANCE,
                "{name} {mode:?} {error:?} to {success:?} is {distance} in Oklab, below {MINIMUM_DISTANCE}"
            );
        }
    }
}

fn oklab_distance(first: Rgb, second: Rgb) -> f64 {
    let [lightness, a, b] = oklab(first);
    let [other_lightness, other_a, other_b] = oklab(second);
    (lightness - other_lightness)
        .hypot(a - other_a)
        .hypot(b - other_b)
}

fn oklab(colour: Rgb) -> [f64; 3] {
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

    let rgb = [colour.red, colour.green, colour.blue].map(linear);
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
