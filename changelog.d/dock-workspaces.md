### Added

- Use `workspace::dock_area` for full-window panel trees. With `tiles`,
  `tiles::resizable` lets the tree handle divider dragging.
- Reserve a protected dock strip with `protected_surface::show_docked`
  or `docked_pair`. Targets keep at least 48 points in both directions.

### Fixed

- Panel tabs keep a reachable menu at narrow widths. Tab panels expose
  their visible bounds and disabled state to assistive technology.
