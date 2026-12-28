# Changelog

## Unreleased

See the [pending fragments](changelog.d/).

## 0.1.0

### Added

- Choose a personal or team profile, an accent and one of four desktop modes.
  Validate custom colours and surfaces in the dependency-free `flieder-design`.
- Load shared labels and application resources with the `flieder-i18n` Fluent
  runtime, including language fallback, attributes and plural forms.
- Use `flieder-egui` with egui 0.38.1 for accessible actions, wrapping live
  notices, progress and keyboard selection of themes and modes. Enable
  `fluent` and `noto-sans` for translated labels and the common UI family.

### Fixed

- Text selection remains legible in all four modes. Install the text edit
  provider with `appearance::install` to separate focus and selection.
- Selected toggles retain their contrasting fill when button frames are hidden.
