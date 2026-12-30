### Added

- Measure a page heading and its actions with `workspace::measure_headline`.
- Disable the narrow inspector with `Details::set_inspector_enabled(false)`.
  Use `Message::ShowDetails` and `Message::BackToList` for the route.

### Fixed

- Returning from narrow details restores the opening row and scroll
  position when the item remains available.
