### Changed

- Personal high contrast palettes distinguish success from warnings in
  Dark and use a coral cross on black for errors in Light. Use
  `Palette::error_marker()` for the paired colours and `Palette::error`
  for running text. Web hosts can opt in with `status.css` and
  `data-flieder-status="neutral"`. Keep explicit theme and system colours.
- Measure passive status labels with `Badge::width` in the active view.
  The width includes the frame and any error symbol so the full label
  fits at the edge of a panel.
