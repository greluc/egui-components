/// An opaque sRGB colour with eight bits per channel.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Rgb {
    /// Red intensity.
    pub red: u8,
    /// Green intensity.
    pub green: u8,
    /// Blue intensity.
    pub blue: u8,
}

impl Rgb {
    /// Large brand surfaces with white typography.
    pub const AUBERGINE: Self = Self::new(0x3c, 0x1f, 0x66);
    /// Identity highlight for marks and print.
    pub const LIME: Self = Self::new(0xb2, 0xec, 0x5e);
    /// Violet seed for links, focus and selection.
    pub const VIOLET: Self = Self::new(0x58, 0x27, 0x9c);
    /// Warm orange accent seed.
    pub const ORANGE: Self = Self::new(0xe7, 0x7e, 0x23);
    /// Sky blue accent seed.
    pub const SKY: Self = Self::new(0x7c, 0xc3, 0xef);
    /// Teal accent seed.
    pub const TEAL: Self = Self::new(0x00, 0x84, 0x78);
    pub(crate) const CORAL: Self = Self::new(0xff, 0x8c, 0x80);
    /// Dark contrast canvas.
    pub const BLACK: Self = Self::new(0, 0, 0);
    /// Light contrast canvas.
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// Builds a colour from sRGB channels.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// Parses an opaque sRGB colour in `#RRGGBB` form.
    #[must_use]
    pub fn from_hex(text: &str) -> Option<Self> {
        const HEX_DIGITS: usize = 6;

        let digits = text.strip_prefix('#')?;
        if digits.len() != HEX_DIGITS || !digits.as_bytes().iter().all(u8::is_ascii_hexdigit) {
            return None;
        }
        let [_, red, green, blue] = u32::from_str_radix(digits, 16).ok()?.to_be_bytes();
        Some(Self::new(red, green, blue))
    }

    fn luminance(self) -> f64 {
        fn linear(channel: u8) -> f64 {
            let value = f64::from(channel) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        let red = 0.2126 * linear(self.red);
        let green = 0.7152 * linear(self.green);
        let blue = 0.0722 * linear(self.blue);
        red + green + blue
    }

    /// Returns the WCAG contrast ratio for two opaque colours.
    #[must_use]
    pub fn contrast(self, other: Self) -> f64 {
        let first = self.luminance();
        let second = other.luminance();
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }

    pub(crate) const fn tint(self, target: Self) -> Self {
        const fn shift(from: u8, to: u8) -> u8 {
            let step = from.abs_diff(to).div_ceil(8);
            if from < to { from + step } else { from - step }
        }
        Self::new(
            shift(self.red, target.red),
            shift(self.green, target.green),
            shift(self.blue, target.blue),
        )
    }
}
