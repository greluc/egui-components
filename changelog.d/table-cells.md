### Added

- `Collection::cell_navigation` moves focus between table cells without
  changing row selection. `with_row_name` lets the host name each row from
  its non-blank values. Rows and focused cells expose the projected count.

### Fixed

- A visible last row keeps its focus in view after sorting when the
  viewport contains a partial row.
