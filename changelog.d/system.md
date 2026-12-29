### Added

- Check pack IDs before loading a picker. Wake one view with
  `ViewTheme::update`. Distinguish a missing colour signal from an
  explicit lack of preference. Apply text, cursor and motion settings
  independently and compensate for text already included in display DPI.
- Use `SymbolInk::resolve` and `symbol::paint` to back a host symbol only
  when both approved colours lack contrast on the current surface.
