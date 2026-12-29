### Added

- Load product and plug-in translations in independent, versioned
  `CatalogueExtensions`. Each has its own fallback languages and corrections.
  Checked edits preserve inactive sources byte for byte.
- Apply an in-memory FTL correction with `Loader::correction_source`.
