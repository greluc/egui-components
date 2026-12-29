### Added

- `Choices::with_hint` shows localised help under a combo box and supplies
  its accessible description. Pass `None` to clear both.
- On macOS, Command+full stop cancels an open combo box and restores focus.
  Handle the dialog shortcut after the fields to receive the next press.
