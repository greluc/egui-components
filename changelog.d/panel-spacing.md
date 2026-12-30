### Changed

- Touch panel tabs keep 12 points clear of the menu, including when a
  parent clips the panel. Pass the measured menu width to
  `Bar::panel_tabs_with` and allow a second row below 108 points for a
  48-point menu. Desktop spacing stays the same.
- Panel tabs, the command gap and the menu share one surface and divider.
