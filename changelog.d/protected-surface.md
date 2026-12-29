### Added

- Reserve accessible, host-painted controls above work-area dialogs with
  `protected_surface::show`. Use `protected_surface::pair` to fit two
  independent commands with up to three translated captions at the
  current font size. The host owns activation and release.
  Ordinary commands retain their modal interaction rules.
