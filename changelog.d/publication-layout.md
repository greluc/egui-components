### Added

- Read print spacing and table metrics from `flieder_design::document`
  and resolve table colours with `Mode::document_table()`. The 0.75 pt
  row divider meets the 0.25 mm minimum in both orientations.

### Changed

- Use the shared [print measurements](../tokens/document-layout.json) for
  headings and tables. Landscape examples continue on a second page.
  Mark numeric fields with `---:` in the Markdown table separator.
- Refresh the built-in violet accent across modes. Update bundled copies
  of the standard palette together with the dark selection surface.
  Preserve personal themes and system colour pairs.

### Fixed

- Active toggles keep their paired text colour when a host supplies a
  general text override.
