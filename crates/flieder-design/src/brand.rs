use crate::{Mode, Palette, Rgb, Surfaces};

const VIOLET_ON_DARK: Rgb = Rgb::new(0xbd, 0x75, 0xff);
const VIOLET_ON_LIGHT: Rgb = Rgb::new(0x67, 0x20, 0xb0);

impl Mode {
    /// Returns the shared ink for publication headings on the mode's paper.
    #[must_use]
    pub const fn document_heading(self) -> Rgb {
        if self.is_dark() {
            VIOLET_ON_DARK
        } else {
            VIOLET_ON_LIGHT
        }
    }

    /// Returns the ink for underlined links on the mode's paper.
    #[must_use]
    pub const fn document_link(self) -> Rgb {
        if self.is_dark() {
            Rgb::new(0x59, 0xb3, 0xff)
        } else {
            Rgb::new(0x15, 0x4e, 0x96)
        }
    }
}

impl Palette {
    /// Resolves the greluc default for a mode. Use [`Self::new`] for a personal accent.
    #[must_use]
    pub const fn brand(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self {
                mode,
                canvas: Rgb::new(0x10, 0x18, 0x1e),
                panel: Rgb::new(0x20, 0x2e, 0x39),
                control: Rgb::new(0x20, 0x2e, 0x39),
                selection: Rgb::new(0x36, 0x26, 0x57),
                text: Rgb::new(0xf7, 0xf9, 0xfc),
                secondary: Rgb::new(0xc0, 0xcd, 0xd8),
                border: Rgb::new(0x70, 0x85, 0x93),
                accent: VIOLET_ON_DARK,
                warning: Rgb::new(0xff, 0xc4, 0x72),
                error: Rgb::new(0xff, 0x8c, 0x80),
                success: Rgb::new(0x50, 0xdc, 0xad),
                accent_fill: Rgb::LIME,
                on_accent: Rgb::new(0x15, 0x23, 0x05),
            },
            Mode::Light => Self {
                mode,
                canvas: Rgb::new(0xf4, 0xf6, 0xf7),
                panel: Rgb::WHITE,
                control: Rgb::WHITE,
                selection: Rgb::new(0xed, 0xe6, 0xf9),
                text: Rgb::new(0x19, 0x22, 0x2d),
                secondary: Rgb::new(0x4e, 0x5e, 0x6d),
                border: Rgb::new(0x78, 0x84, 0x8f),
                accent: VIOLET_ON_LIGHT,
                warning: Rgb::new(0x94, 0x54, 0x05),
                error: Rgb::new(0xb6, 0x00, 0x18),
                success: Rgb::new(0x08, 0x6a, 0x4a),
                accent_fill: Rgb::new(0x40, 0x21, 0x6d),
                on_accent: Rgb::WHITE,
            },
            Mode::DarkContrast => Self {
                mode,
                canvas: Rgb::BLACK,
                panel: Rgb::BLACK,
                control: Rgb::BLACK,
                selection: Rgb::new(0x10, 0x14, 0x18),
                text: Rgb::WHITE,
                secondary: Rgb::WHITE,
                border: Rgb::WHITE,
                accent: Rgb::new(0xc3, 0x83, 0xff),
                warning: Rgb::new(0xff, 0xba, 0x00),
                error: Rgb::new(0xff, 0x7a, 0x6b),
                success: Rgb::new(0x00, 0xff, 0x81),
                accent_fill: Rgb::AUBERGINE,
                on_accent: Rgb::WHITE,
            },
            Mode::LightContrast => Self {
                mode,
                canvas: Rgb::WHITE,
                panel: Rgb::WHITE,
                control: Rgb::WHITE,
                selection: Rgb::new(0xe5, 0xeb, 0xf1),
                text: Rgb::BLACK,
                secondary: Rgb::BLACK,
                border: Rgb::BLACK,
                accent: VIOLET_ON_LIGHT,
                warning: Rgb::new(0x70, 0x34, 0x00),
                error: Rgb::new(0x90, 0x00, 0x14),
                success: Rgb::new(0x00, 0x4f, 0x30),
                accent_fill: Rgb::AUBERGINE,
                on_accent: Rgb::WHITE,
            },
        }
    }

    pub(crate) const fn surfaces(self) -> Surfaces {
        Surfaces {
            canvas: self.canvas,
            panel: self.panel,
            control: self.control,
            selection: Some(self.selection),
        }
    }
}
