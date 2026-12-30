### Added

- Pair labelled tabs with the new Tabler roles `Browse`, `Compare`, `Query`,
  `Language`, `Tags`, `Object` and `Person` through the `icons` feature.
- Use `workspace::NavigationHeader` for an optional host mark, name,
  status and ordinary commands. The measured tabs move to their own
  row when space runs out.
- Scrolling tab lists expose their viewport, horizontal range and
  available scroll actions to assistive technology.

### Changed

- Workspace tabs without artwork centre their titles and reserve no
  symbol space. Recheck narrow layouts with `Bar::tabs_width` and the
  actual translated titles.
