# Changelog

## Unreleased

See the [pending fragments](changelog.d/).

## 0.2.0

### Added

- Use the greluc brand handbook, portable DTCG tokens, CSS gallery, Tabler
  icons and email signatures across projects. Adopt the violet palette
  with `Palette::brand` or `appearance::brand`. Existing colour APIs remain
  available for migration and external hosts.
- Create presentations, reports, technical references and user guides in
  four appearances with editable Office, OpenDocument and HTML templates.
  Start engineering drawings in TechDraw, DXF or Draw with A4 and A3 proofs.
- Use `Field` for labelled editors, `responsive::panes` for reflow,
  `dialog::preview` for inspection and `status::show` for pending work.
  Translate `egui-busy` in host catalogues and key lookups by message ID.
- Try plots, tables, SVG icons, docks, tiles and a native WebView in
  Studio. The optional integration package is available from source.

### Changed

- Remeasure touch and hybrid layouts for targets of 48 logical points,
  up from 44, with a 12-point gap. Use `Density::for_input` for simultaneous
  inputs and `Viewport` to fit related work areas. Disabled actions use
  a dashed outline and retain full text contrast in the greluc style.
- Start interactive surfaces in System. Use Dark without a colour signal
  and for fixed editions. Choose the light handbook or drawing proofs for
  paper. Set `data-print="light"` on the HTML root for a light paper copy.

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
