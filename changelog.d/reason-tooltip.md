### Added

- Use `Item::disabled_with_tooltip(reason)` for a localised menu explanation
  on hover or focus. Pair it with `Bar::focus_disabled()` for keyboard access.
  AccessKit retains the description while the tooltip is closed.
  `Item::disabled_with_reason` continues to show the explanation inline.
