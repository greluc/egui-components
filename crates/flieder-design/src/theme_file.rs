use std::fs::File;
use std::io;
use std::path::Path;

use toml::{Table, Value};

use crate::{
    ControlColours, ControlSurfaces, Focus, Mode, Palette, Rgb, Selection, Surfaces, ThemeDocument,
    ThemeFileError, ThemeRole,
};

/// A validated, named theme covering every common mode.
#[derive(Clone, Debug)]
pub struct ThemeFile {
    id: String,
    name: String,
    accent: Rgb,
    dark: Variant,
    light: Variant,
    dark_contrast: Variant,
    light_contrast: Variant,
}

impl ThemeFile {
    /// Maximum byte length of a legacy schema 1 file.
    pub const LEGACY_MAX_BYTES: usize = 64 * 1024;

    /// Reads a local UTF-8 theme for display, including optional extension envelopes.
    ///
    /// # Errors
    /// Reports file errors, unsupported schema, invalid roles and failing contrast.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ThemeFileError> {
        use io::Read;

        let mut bytes = Vec::new();
        File::open(path.as_ref())?
            .take(ThemeDocument::MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > ThemeDocument::MAX_BYTES {
            return Err(ThemeFileError::TooLarge);
        }
        let text = str::from_utf8(&bytes).map_err(|_| ThemeFileError::Encoding)?;
        Self::parse(text)
    }

    /// Resolves every mode before making any part of the theme available.
    ///
    /// # Errors
    /// Rejects oversized or malformed TOML, unknown fields and insufficient contrast.
    pub fn parse(text: &str) -> Result<Self, ThemeFileError> {
        let mut data = Self::decode(text)?;
        if data.get("schema").and_then(Value::as_integer) == Some(ThemeDocument::SCHEMA) {
            return ThemeDocument::common(&data).map_err(ThemeFileError::Document);
        }
        data.remove("schema");
        Self::resolve(data)
    }

    pub(crate) fn decode(text: &str) -> Result<Table, ThemeFileError> {
        if text.len() > ThemeDocument::MAX_BYTES {
            return Err(ThemeFileError::TooLarge);
        }
        let data = text.parse::<Table>().map_err(ThemeFileError::Syntax)?;
        match data.get("schema").and_then(Value::as_integer) {
            Some(1) if text.len() > Self::LEGACY_MAX_BYTES => Err(ThemeFileError::TooLarge),
            Some(1 | ThemeDocument::SCHEMA) => Ok(data),
            _ => Err(ThemeFileError::Schema),
        }
    }

    pub(crate) fn resolve(mut data: Table) -> Result<Self, ThemeFileError> {
        let id = string(&mut data, "id")?;
        if !id
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
            || id == "."
            || id == ".."
        {
            return Err(ThemeFileError::Field("id".into()));
        }
        let name = string(&mut data, "name")?;
        let accent =
            colour(&mut data, "accent")?.ok_or_else(|| ThemeFileError::Field("accent".into()))?;
        let file = Self {
            id,
            name,
            accent,
            dark: Variant::resolve(&mut data, Mode::Dark, accent)?,
            light: Variant::resolve(&mut data, Mode::Light, accent)?,
            dark_contrast: Variant::resolve(&mut data, Mode::DarkContrast, accent)?,
            light_contrast: Variant::resolve(&mut data, Mode::LightContrast, accent)?,
        };
        finish(data)?;
        Ok(file)
    }

    /// Stable host selection key, independent of the displayed name.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Plain display name from the file.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Unmodified user seed for the accent editor.
    #[must_use]
    pub const fn accent(&self) -> Rgb {
        self.accent
    }

    /// Returns the resolved palette for the chosen mode.
    #[must_use]
    pub const fn palette(&self, mode: Mode) -> &Palette {
        &self.variant(mode).palette
    }

    /// Returns the matching independent control roles.
    #[must_use]
    pub const fn controls(&self, mode: Mode) -> ControlColours {
        self.variant(mode).controls
    }

    const fn variant(&self, mode: Mode) -> &Variant {
        match mode {
            Mode::Dark => &self.dark,
            Mode::Light => &self.light,
            Mode::DarkContrast => &self.dark_contrast,
            Mode::LightContrast => &self.light_contrast,
        }
    }
}

#[derive(Clone, Debug)]
struct Variant {
    palette: Palette,
    controls: ControlColours,
}

impl Variant {
    fn resolve(data: &mut Table, mode: Mode, seed: Rgb) -> Result<Self, ThemeFileError> {
        let key = mode.token_name();
        let values = match data.remove(key) {
            Some(Value::Table(table)) => table,
            None => Table::new(),
            Some(_) => return Err(ThemeFileError::Field(key.into())),
        };
        Self::from_values(values, mode, seed).map_err(|error| {
            if let ThemeFileError::Field(field) = error {
                ThemeFileError::Field(format!("{key}.{field}"))
            } else {
                error
            }
        })
    }

    fn from_values(mut values: Table, mode: Mode, seed: Rgb) -> Result<Self, ThemeFileError> {
        let mut surfaces = Surfaces::for_mode(mode);
        surfaces.selection = colour(&mut values, ThemeRole::Selection.key())?;
        for (role, current) in [
            (ThemeRole::Canvas.key(), &mut surfaces.canvas),
            (ThemeRole::Panel.key(), &mut surfaces.panel),
            (ThemeRole::Control.key(), &mut surfaces.control),
        ] {
            if let Some(value) = colour(&mut values, role)? {
                *current = value;
            }
        }
        let mut palette = Palette::from_surfaces(mode, seed, surfaces);
        for (role, current) in [
            (ThemeRole::Text.key(), &mut palette.text),
            (ThemeRole::Secondary.key(), &mut palette.secondary),
            (ThemeRole::Border.key(), &mut palette.border),
            (ThemeRole::Accent.key(), &mut palette.accent),
            (ThemeRole::AccentFill.key(), &mut palette.accent_fill),
            (ThemeRole::OnAccent.key(), &mut palette.on_accent),
            (ThemeRole::Warning.key(), &mut palette.warning),
            (ThemeRole::Error.key(), &mut palette.error),
            (ThemeRole::Success.key(), &mut palette.success),
        ] {
            if let Some(value) = colour(&mut values, role)? {
                *current = value;
            }
        }
        let controls = control_colours(&mut values, &palette)?;
        finish(values)?;
        controls
            .validate(&palette)
            .map_err(|error| ThemeFileError::Contrast { mode, error })?;
        Ok(Self { palette, controls })
    }
}

fn control_colours(values: &mut Table, p: &Palette) -> Result<ControlColours, ThemeFileError> {
    let focus = Focus::new(
        colour(values, ThemeRole::FocusRing.key())?.unwrap_or(p.accent),
        colour(values, ThemeRole::FocusInner.key())?.unwrap_or(p.on_accent),
    );
    let selection = Selection::new(
        colour(values, ThemeRole::ItemFill.key())?.unwrap_or(p.selection),
        colour(values, ThemeRole::ItemInk.key())?.unwrap_or(p.text),
        colour(values, ThemeRole::Indicator.key())?.unwrap_or(p.accent),
    );
    let controls = ControlColours::new(
        colour(values, ThemeRole::Link.key())?.unwrap_or(p.accent),
        colour(values, ThemeRole::Edge.key())?.unwrap_or(p.accent),
        focus,
        selection,
    );
    let raised = colour(values, ThemeRole::Raised.key())?;
    let hovered = colour(values, ThemeRole::Hovered.key())?;
    let pressed = colour(values, ThemeRole::Pressed.key())?;
    if raised.is_none() && hovered.is_none() && pressed.is_none() {
        return Ok(controls);
    }
    Ok(controls.with_surfaces(ControlSurfaces::new(
        raised.unwrap_or(p.control),
        hovered.unwrap_or(p.control),
        pressed.unwrap_or(p.selection),
    )))
}

fn string(data: &mut Table, key: &str) -> Result<String, ThemeFileError> {
    match data.remove(key) {
        Some(Value::String(text))
            if !text.trim().is_empty() && !text.contains(char::is_control) =>
        {
            Ok(text)
        }
        _ => Err(ThemeFileError::Field(key.into())),
    }
}

fn colour(data: &mut Table, key: &str) -> Result<Option<Rgb>, ThemeFileError> {
    data.remove(key)
        .map(|value| {
            value
                .as_str()
                .and_then(Rgb::from_hex)
                .ok_or_else(|| ThemeFileError::Field(key.into()))
        })
        .transpose()
}

fn finish(data: Table) -> Result<(), ThemeFileError> {
    if let Some((key, _)) = data.into_iter().next() {
        return Err(ThemeFileError::Field(key));
    }
    Ok(())
}
