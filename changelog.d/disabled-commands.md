### Added

- Call `Bar::focus_disabled()` to include disabled commands in menu
  navigation. Use `Item::disabled_with_reason` to show a localised
  explanation in the menu and its AccessKit description. Disabled
  commands remain unavailable and are skipped by default.
