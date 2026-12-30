/// Cell insets and the internal horizontal rule in print points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableMetrics {
    /// Padding on each side.
    pub padding_x: u8,
    /// Padding above and below cell content.
    pub padding_y: u8,
    /// Decorative line width between data rows.
    pub rule: f32,
}

/// Shared geometry for tables in portrait and landscape documents.
pub const TABLE: TableMetrics = TableMetrics {
    padding_x: 8,
    padding_y: 6,
    rule: 0.75,
};
