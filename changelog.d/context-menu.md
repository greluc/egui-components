### Added

- `Bar::context_menu_outcome_at` reports whether a row menu stays open,
  closes or returns a choice. Clear its target and call
  `navigation::close_context_menu` before switching workspaces.
  `Bar::context_menu_at` still returns the optional event.
