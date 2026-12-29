### Added

- `dialog::form` keeps actions separate from scrolling fields and accepts
  a valid single-line edit before triggering the safe primary choice.
  Escape or Command+Period on macOS discards the active draft first.
  A second cancellation closes the form and restores focus.
