### Added

- Apply a complete personal palette with `appearance::complete`. Use
  `ViewTheme` for independent views and pop-ups, `ControlColours` for
  separate link, outline, focus, selection and button colours, and
  `selection::row` for selected content with a visible marker.
- Choose named packs with `theme_picker::show_packs` and preview or reset
  custom accents with `theme_editor`. Studio synchronises personal
  palettes with the embedded document through `webview::apply_palette`.

### Changed

- The egui integration guide treats violet as the greluc default.
  Keep personal theme choices, user packs and saved preferences when
  adopting Flieder UI. Existing entry points and brand palettes are retained.
