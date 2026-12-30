use crate::{Mode, Palette, Rgb, Surfaces};

impl Palette {
    /// Resolves the greluc default for a mode. Use [`Self::new`] for a personal accent.
    #[must_use]
    pub const fn brand(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self {
                mode,
                canvas: Rgb::new(0x16, 0x18, 0x1c),
                panel: Rgb::new(0x22, 0x25, 0x2a),
                control: Rgb::new(0x27, 0x14, 0x43),
                selection: Rgb::new(0x35, 0x07, 0x62),
                text: Rgb::WHITE,
                secondary: Rgb::new(0xda, 0xdb, 0xdf),
                border: Rgb::new(0x96, 0x52, 0xff),
                accent: Rgb::new(0xa6, 0x73, 0xff),
                warning: Rgb::new(0xff, 0xb0, 0x00),
                error: Rgb::new(0xff, 0x4c, 0x42),
                success: Rgb::new(0x00, 0xe6, 0x81),
                accent_fill: Rgb::LIME,
                on_accent: Rgb::AUBERGINE,
            },
            Mode::Light => Self {
                mode,
                canvas: Rgb::new(0xf1, 0xf2, 0xf4),
                panel: Rgb::WHITE,
                control: Rgb::WHITE,
                selection: Rgb::new(0xe1, 0xd2, 0xff),
                text: Rgb::new(0x16, 0x09, 0x2c),
                secondary: Rgb::new(0x38, 0x23, 0x54),
                border: Rgb::new(0x70, 0x1f, 0xce),
                accent: Rgb::new(0x64, 0x00, 0xce),
                warning: Rgb::new(0x8c, 0x41, 0x00),
                error: Rgb::new(0xb6, 0x00, 0x18),
                success: Rgb::new(0x00, 0x64, 0x42),
                accent_fill: Rgb::LIME,
                on_accent: Rgb::AUBERGINE,
            },
            Mode::DarkContrast => Self {
                mode,
                canvas: Rgb::BLACK,
                panel: Rgb::BLACK,
                control: Rgb::new(0x10, 0x10, 0x10),
                selection: Rgb::new(0x21, 0x00, 0x44),
                text: Rgb::WHITE,
                secondary: Rgb::WHITE,
                border: Rgb::WHITE,
                accent: Rgb::new(0xc3, 0x8a, 0xff),
                warning: Rgb::new(0xff, 0xba, 0x00),
                error: Rgb::new(0xff, 0x7a, 0x6b),
                success: Rgb::new(0x00, 0xff, 0x81),
                accent_fill: Rgb::LIME,
                on_accent: Rgb::AUBERGINE,
            },
            Mode::LightContrast => Self {
                mode,
                canvas: Rgb::WHITE,
                panel: Rgb::WHITE,
                control: Rgb::new(0xf8, 0xf8, 0xf8),
                selection: Rgb::new(0xe7, 0xde, 0xff),
                text: Rgb::BLACK,
                secondary: Rgb::BLACK,
                border: Rgb::BLACK,
                accent: Rgb::new(0x54, 0x00, 0xba),
                warning: Rgb::new(0x70, 0x34, 0x00),
                error: Rgb::new(0x90, 0x00, 0x14),
                success: Rgb::new(0x00, 0x4f, 0x30),
                accent_fill: Rgb::LIME,
                on_accent: Rgb::AUBERGINE,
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
