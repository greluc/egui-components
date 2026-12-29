/// A visual caption independent of the searchable and accessible cell value.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Cell<'a> {
    text: &'a str,
    symbol: Option<&'a str>,
    badge: Option<&'a str>,
}
impl<'a> Cell<'a> {
    /// Uses this visual caption for the visible row only.
    pub const fn new(text: &'a str) -> Self {
        Self {
            text,
            symbol: None,
            badge: None,
        }
    }
    /// Prefixes a short glyph in the current selection foreground.
    pub const fn symbol(mut self, glyph: &'a str) -> Self {
        self.symbol = Some(glyph);
        self
    }
    /// Suffixes a bounded annotation in the same line box.
    pub const fn badge(mut self, label: &'a str) -> Self {
        self.badge = Some(label);
        self
    }
    pub(super) fn caption(self) -> std::borrow::Cow<'a, str> {
        match (self.symbol, self.badge) {
            (None, None) => self.text.into(),
            (Some(prefix), None) => format!("{prefix} {}", self.text).into(),
            (None, Some(end)) => format!("{} [{end}]", self.text).into(),
            (Some(prefix), Some(end)) => format!("{prefix} {} [{end}]", self.text).into(),
        }
    }
}
