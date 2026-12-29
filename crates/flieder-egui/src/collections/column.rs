/// Direction of a stable column sort.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    /// Smaller values first.
    Ascending,
    /// Larger values first.
    Descending,
}

/// Column and direction requested from the host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sort {
    /// Zero-based index in the supplied columns.
    pub column: usize,
    /// Requested comparison order.
    pub direction: Direction,
}

impl Sort {
    pub(super) fn next(column: usize, active: Option<Self>) -> Self {
        let descending = active
            == Some(Self {
                column,
                direction: Direction::Ascending,
            });
        Self {
            column,
            direction: if descending {
                Direction::Descending
            } else {
                Direction::Ascending
            },
        }
    }
}

/// A localised column heading and cell alignment.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Column<'a> {
    pub(super) label: &'a str,
    pub(super) numeric: bool,
    pub(super) sorted: Option<(&'a str, &'a str)>,
}

impl<'a> Column<'a> {
    /// Creates a text column.
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            numeric: false,
            sorted: None,
        }
    }

    /// Aligns numbers to the end of the cell.
    pub const fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    /// Provides full accessible names including the sort direction in words.
    pub const fn sortable(mut self, ascending: &'a str, descending: &'a str) -> Self {
        self.sorted = Some((ascending, descending));
        self
    }
}
