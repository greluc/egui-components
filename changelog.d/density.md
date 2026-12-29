### Added

- Choose an automatic or fixed control size independently of colour with
  `DensityPreference` and `density_picker::show`. Use `Capabilities::Hybrid`
  to honour explicit desktop sizes on computers with a touch screen.
- Use `segmented::show` for radio groups, `Action::toolbar` for short
  commands, `Field::search` for labelled searches and `ControlLayout` to
  measure custom controls. Register existing fonts with
  `typography::install_host` without enabling `noto-sans`.

### Changed

- Standard compact commands reserve 32 points. Control labels follow
  the active size and enlarge with the host's text preferences. Remove
  fixed button dimensions and remeasure cached rows when switching size.
