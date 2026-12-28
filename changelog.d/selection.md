### Fixed

- Text selection uses readable foreground and background colours in all four
  modes. Call `appearance::install(&context)` once per egui context at start-up
  to give editable and read-only fields an independent focus outline.
  This replaces the text edit style provider and uses the pinned egui theme API.
- Selected toggles retain their contrasting fill when the host hides button frames.
