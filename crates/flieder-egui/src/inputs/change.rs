/// A transient adjustment to a value owned by the application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
#[non_exhaustive]
pub enum Change<T> {
    /// Display a distinct draft without accepting it.
    Preview(T),
    /// Offer a final value once, subject to the application's decision.
    Commit {
        /// The complete proposed value, even on release without motion.
        value: T,
        /// True if this event also introduces a new preview value.
        changed: bool,
    },
    /// Discard any preview and restore the application's confirmed value.
    Revert,
}

impl<T> Change<T> {
    pub(super) fn map<U>(self, convert: impl FnOnce(T) -> U) -> Change<U> {
        match self {
            Self::Preview(value) => Change::Preview(convert(value)),
            Self::Commit { value, changed } => Change::Commit {
                value: convert(value),
                changed,
            },
            Self::Revert => Change::Revert,
        }
    }

    /// Resolves the value to display during this pass.
    #[must_use]
    pub fn display(self, confirmed: T) -> T {
        match self {
            Self::Preview(value) | Self::Commit { value, .. } => value,
            Self::Revert => confirmed,
        }
    }
}
