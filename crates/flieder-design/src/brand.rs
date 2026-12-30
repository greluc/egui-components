use crate::{Mode, Palette, Rgb, Surfaces};

impl Palette {
    /// Resolves the greluc default for a mode. Use [`Self::new`] for a personal accent.
    #[must_use]
    pub const fn brand(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self {
                mode,
                canvas: Rgb::new(0x14, 0x17, 0x1c),
                panel: Rgb::new(0x24, 0x29, 0x30),
                control: Rgb::new(0x33, 0x3a, 0x43),
                selection: Rgb::new(0x36, 0x42, 0x4e),
                text: Rgb::new(0xf4, 0xf6, 0xfa),
                secondary: Rgb::new(0xc0, 0xc8, 0xd3),
                border: Rgb::new(0x94, 0xa1, 0xaf),
                accent: Rgb::new(0xc1, 0xa8, 0xff),
                warning: Rgb::new(0xff, 0xb0, 0x00),
                error: Rgb::new(0xff, 0x8c, 0x80),
                success: Rgb::new(0x00, 0xe6, 0x81),
                accent_fill: Rgb::AUBERGINE,
                on_accent: Rgb::new(0xf4, 0xf6, 0xfa),
            },
            Mode::Light => Self {
                mode,
                canvas: Rgb::new(0xdf, 0xe3, 0xe8),
                panel: Rgb::WHITE,
                control: Rgb::new(0xf3, 0xf5, 0xf7),
                selection: Rgb::new(0xe4, 0xed, 0xf5),
                text: Rgb::new(0x19, 0x23, 0x31),
                secondary: Rgb::new(0x48, 0x57, 0x67),
                border: Rgb::new(0x65, 0x71, 0x7f),
                accent: Rgb::VIOLET,
                warning: Rgb::new(0x8c, 0x41, 0x00),
                error: Rgb::new(0xb6, 0x00, 0x18),
                success: Rgb::new(0x00, 0x64, 0x42),
                accent_fill: Rgb::AUBERGINE,
                on_accent: Rgb::new(0xf4, 0xf6, 0xfa),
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
                accent: Rgb::new(0xd7, 0xbf, 0xff),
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
                accent: Rgb::new(0x48, 0x00, 0x88),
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
