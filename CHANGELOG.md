# Changelog

## Unreleased

See the [pending fragments](changelog.d/).

## 0.12.0

Pin direct Flieder dependencies to `=0.12.0` together after publication.
Existing calls remain valid. Review the [migration checks](docs/design/verification.md#flieder-ui-0120)
before accepting a new catalogue or updating personal themes.

### Changed

- Named Fluent catalogues reject cycles and patterns above 16 KiB after
  expanding references. Recheck translations with their corrections before
  switching catalogues. Use the source path, line and typed cause to report
  the affected message, term or attribute. Trusted anonymous application
  resources keep their existing loading policy.
- Personal high contrast palettes separate success from warnings in Dark
  and use a coral cross on black for errors in Light. Use
  `Palette::error_marker()` for the paired colours and `Palette::error`
  for running text. Web hosts can opt in with `status.css` and
  `data-flieder-status="neutral"`. Explicit theme and system colours take precedence.

### Fixed

- `Badge::width` includes the frame and any error symbol so the full
  status label fits at the edge of a panel. Measure it in the active view.

## 0.11.3

Pin direct Flieder dependencies to `=0.11.3` together after publication.
Existing calls and features stay the same. See the [migration checks](docs/design/verification.md#flieder-ui-0113)
for hosts that restore focus or scroll position themselves.

### Fixed

- Returning from narrow details restores keyboard focus to the collection
  and keeps the active row or cell in place after scrolling the preview.
  If the item disappears, the enabled details command receives focus.

## 0.11.2

Pin direct Flieder dependencies to `=0.11.2` together after publication.
Existing Rust calls and features stay the same. Hosts that ship HTML
documents should follow the [migration checks](docs/design/verification.md#flieder-ui-0112).

### Fixed

- Document tables pass the Nu Html Checker with CSS checking enabled.
  Refresh the token sheet and `publication.css` together in offline copies.
  The selected palette supplies both table paper and alternating rows.

## 0.11.1

Pin direct Flieder dependencies to `=0.11.1` together after publication.
Keep the existing feature flags and follow the [migration checks](docs/design/verification.md#flieder-ui-0111).

### Added

- Use [`reading::heading` and `reading::label`](docs/reading-editors.md#standalone-headings-and-labels)
  for standalone text that needs the same reading order as notices.

### Fixed

- Notices and action captions keep right-to-left words in reading order
  across font changes. Accessible names and copied notice text retain
  their logical order, including embedded Latin names and numbers.
- Workspace tabs keep letters and icons whole at both scroll edges.
  Hover reveals the full title, which remains available to screen readers.
  Existing calls to `Bar::tabs` need no changes.

## 0.11.0

Pin direct Flieder dependencies to `=0.11.0` together. Existing callers
can keep their settings and feature flags. See the [migration checks](docs/design/verification.md#flieder-ui-0110).

### Added

- `workspace::NavigationHeader::mark_gap` sets the gap between a visible
  mark and the name in logical points. Omitting it keeps the current
  item spacing. A hidden mark takes no space.
- Use `Details::set_inspector_placement(InspectorPlacement::Top)` to
  reveal more of a narrow preview when opening details beneath filters.
  The default keeps a visible return command in place.

### Fixed

- A partially visible panel tab fits its caption inside the scroll
  viewport. Hover reveals the full title. The accessible name, hit
  target and menu position stay the same.

## 0.10.0

### Added

- Add [flieder-web](crates/flieder-web/README.md) for existing Rust web
  applications. Pin direct Flieder dependencies to `=0.10.0`. Keep one
  input binding per mounted root and follow the [migration checks](docs/design/verification.md#flieder-ui-0100).
- Present solid or multi-colour samples as named, passive images with
  `status::swatch`. Disabled rows retain the original data colours.
- Use `workspace::dock_area` for full-window panel trees. With `tiles`,
  `tiles::resizable` lets the tree handle divider dragging.
- Reserve a protected dock strip with `protected_surface::show_docked`
  or `docked_pair`. Targets keep at least 48 points in both directions.
- Use `Mode::document_heading` or the portable `document-heading` token
  for document titles, contents headings and levels one to six. Office,
  PDF and web editions share violet headings on paper and lime titles
  on violet covers. Use `Mode::document_link` or `document-link` for
  underlined blue links.
- Measure a page heading and its actions with `workspace::measure_headline`.
- Disable the narrow inspector with `Details::set_inspector_enabled(false)`.
  Use `Message::ShowDetails` and `Message::BackToList` for the route.
- Use `workspace::panel_viewport` around a single pane's tabs, menu and
  content. The pane scrolls to the focused control when the pane is too
  short for all three controls. Other panes keep their scroll positions.
- Read print spacing and table metrics from `flieder_design::document`
  and resolve table colours with `Mode::document_table()`. The 0.75 pt
  row divider meets the 0.25 mm minimum in both orientations.
- Use `flieder_design::document::SHEET_TITLE` for one-line titles above
  calibrated drawings. Check scale with the [A4 proofs](drawings/README.md#calibrated-sheets)
  in both orientations and all four modes.
- Pass system window, button and selection pairs and a separate link
  colour to `system::Settings::with_forced_colours`. Keep the original
  profile for returning to personal colours.
- Pair labelled tabs with the new Tabler roles `Browse`, `Compare`, `Query`,
  `Language`, `Tags`, `Object` and `Person` through the `icons` feature.
- Use `workspace::NavigationHeader` for an optional host mark, name,
  status and ordinary commands. The measured tabs move to their own
  row when space runs out.
- Scrolling tab lists expose their viewport, horizontal range and
  available scroll actions to assistive technology.

### Changed

- Touch panel tabs keep 12 points clear of the menu, including when a
  parent clips the panel. Pass the measured menu width to
  `Bar::panel_tabs_with` and allow a second row below 108 points for a
  48-point menu. Desktop spacing stays the same.
- Panel tabs, the command gap and the menu share one surface and divider.
- Use the shared [print measurements](tokens/document-layout.json) for
  headings and tables. Landscape examples continue on a second page.
  Mark numeric fields with `---:` in the Markdown table separator.
- Refresh the built-in violet accent across modes. Update bundled copies
  of the standard palette together with the dark selection surface.
  Preserve personal themes and system colour pairs.
- Web pages detect touch through Rust and WebAssembly. Replace the standalone
  `web/input.js` and refresh offline exports. Existing Rust web applications
  can attach the `flieder-web` adapter to their own module.
  When detection is unavailable, controls keep desktop sizes.
- Workspace tabs without artwork centre their titles and reserve no
  symbol space. Recheck narrow layouts with `Bar::tabs_width` and the
  actual translated titles.

### Fixed

- Keep alternating rows on white paper when print and screen colours
  differ. The publication stylesheet respects the A4 orientation selected
  with native radio buttons.
- Use `publication.css` for document headings and tables in existing pages.
  It keeps the title gap without a cover and leaves column sizes to the
  host. Include `article.css` for the [full template](documents/site/README.md#reuse-headings-and-tables).
- Panel tabs keep a reachable menu at narrow widths. Tab panels expose
  their visible bounds and disabled state to assistive technology.
- Returning from narrow details restores the opening row and scroll
  position when the item remains available.
- Active toggles keep their paired text colour when a host supplies a
  general text override.
- A focused segment flush with a fractional scroll boundary no longer
  requests a new frame when its physical pixels are already visible.
- A focused tab no longer pulls a vertically scrolling workspace away
  from its results. Keyboard navigation and layout changes reveal the
  focused tab even when the titles also scroll horizontally.
- Narrow tables keep headings within the visible width and reveal the
  focused column on keyboard navigation and resize. Keep the same table
  ID, column order and state with `cell_navigation()` at every width to
  preserve the active cell and the row that Enter opens.

## 0.9.0

### Added

- Use [shared workspaces](docs/design/workspaces.md) for a protected
  heading, prioritised toolbar, responsive list and inspector. Share
  selection across cards, tables and data sheets. Distinguish workspace
  navigation from local panel tabs.
- Set the default button role independently of emphasis. Handle
  `Event::RequestConfirmation` in the host before executing a command.
- Borrow indexed table projections, reveal corrections in grouped fields
  and supply external labels for sliders. `Number::read_only` accepts
  `None` as well as a numeric reading. Missing and non-finite readings
  show the placeholder.
- Use [greluc and LucWerk artwork](brand/marks/README.md) for personal
  attribution and projects respectively. The repository includes both
  identities, a dedicated 16 px LucWerk symbol and handbook examples.
  Applications retain their own logos.

### Changed

- Design D applies across desktop, web, the brand handbook and templates.
  Dark uses lime actions on slate. Light uses violet on white. Update
  factory profiles, token sheets, embedded styles and reference images
  together. Keep personal themes and protected command surfaces intact.
- Default to desktop sizes when touch is unavailable or unconfirmed.
  A saved Touch choice resumes when touch returns. Update device
  adapters and include `web/input.js` in offline browser examples.
  See the [migration checks](docs/design/verification.md#flieder-ui-090).

## 0.8.0

### Added

- Choose separate dimensions for actions and toolbar controls in a profile.
  Announce a shortcut without binding it and show passive button states.
- Align captions across text, number, choice and shortcut fields.
  Give an unbounded number an optional step without imposing limits.
- Use public editor targets to focus and select text. Limit ordinary
  and masked input without losing the text after a replacement and
  detect rejected input through the editor result.
- Limit the height of a suggestion editor, follow its caret, mark text
  ranges and attach details to candidates. Choosing an option with the
  pointer keeps the editor focused.
- Navigate long lines with the keyboard and inspect or set each reading
  column's horizontal position independently.
- Give table columns relative weights and describe selected rows to
  assistive technology. Equal widths remain the default.
- Set separate pointer, arrow and page distances for sliders and playback.
  Use the track response for focus, request a touch-sized grip and
  select track, fill and grip colours from the current palette.
- Expose an interactive preview as a canvas and keep its focus outline
  inside the visible drawing area.

### Fixed

- Measure an action with its drawn outline and wrap whole commands when
  space runs out. Remove any extra allowance for a primary or destructive
  border in host measurements.
- Keep the focused command in view in low dialogs. Form buttons scroll
  with the body when the fixed footer would crowd out the field.

## 0.7.0

### Changed

- The greluc default pairs violet and lime with neutral grey workspaces
  across Flieder UI, web, email, print, drawings and presentations.
  Controls, focus and status messages use stronger colours. The web gallery
  highlights selector edges on violet. HTML slides use wider control and
  table edges in high contrast.
  `Theme::Violet` selects this default. Personal seeds and installed packs
  keep their colours. Retain the selected theme ID, start surface overrides
  from `profile.surfaces(mode)` and update any bundled copies of the brand
  palette. The token contract adds `brand.highlight`.

## 0.6.0

### Added

- Observe combo opening separately from confirmation, record a shortcut
  on release and distinguish deliberate text submission from validation.
- Supply row-specific names and polite toggle announcements. Display
  passive activity and bounded measurements with stable identities.
- Preview field states, reveal focus in host scroll areas and locate
  complete radio groups through AccessKit.
- Attach adaptive captions and separate units, open forms from transient
  commands, supply indexed rows and query visible or queued notifications.
- Choose `ShortcutField::overlap(KeyOverlap::Cancel)` to stop recording on
  a second distinct press. The default keeps the first key until release.
- Measure commands and compose independent row targets, grouped choices,
  masked editors, suggestions, colour channels and page navigation.
- Lay out wrapping toolbars, resizable panes, decorated cells, lazy trees,
  virtual reports, paired lines, feedback and preview controls.
- Use `progress::Count` and `Task::Running` for integer counts. Format the
  label from `Count::percent()` to match the spoken percentage while
  retaining a continuous fill.

### Fixed

- A focus change validates a pending edit once. A closing list retains
  Enter when its current choice disappears. Hover outlines remain visible
  with identical control fills and a simultaneous focus ring.
- Keep accessible percentages consistent with whole and fractional progress.
- Expose the visible menu frame to AccessKit after scrolling, reflow and
  closing an explanation. Keep the last command reachable in short windows.

### Changed

- Context menus fit the translated commands, align labels on the left and
  preserve touch targets. Review menu reference images in consuming apps.

### Upgrade

- Pin `flieder-design`, `flieder-i18n` and `flieder-egui` together at 0.6.0.
  Keep the existing features, toolchains and external dependencies. See the
  [host checks and rollback](docs/design/verification.md#flieder-ui-060).

## 0.5.1

### Added

- Open a scrollable explanation with F1 or a separate help button when a
  disabled command's tooltip cannot fit beside the menu. Escape and Close
  return focus to the same command. Supply translated button names with
  `Bar::reason_actions`. Existing tooltip calls need no new feature.

### Upgrade

- Pin `flieder-design`, `flieder-i18n` and `flieder-egui` together at 0.5.1.
  External dependencies and Rust minima are unchanged. See the
  [consumer checks and rollback](docs/design/verification.md#flieder-ui-051).

## 0.5.0

### Added

- `dialog::form` keeps actions separate from scrolling fields and accepts
  a valid single-line edit before triggering the safe primary choice.
  Escape or Command+Period on macOS discards the active draft first.
  A second cancellation closes the form and restores focus.
- `Number::show_optional` accepts absent or mixed values with a translated
  placeholder. Opt into `clearable()` to receive `NumberEvent::Cleared`
  separately from an unchanged draft or an explicit zero.
- `ShortcutField` waits for deliberate activation and sends a combination to
  the application's validator. It separates acceptance, rejection and removal.
- `Field::search_with_results` filters immediately, offers a named clear
  button and announces the translated count after 500 ms of quiet.
- Use `inputs::Setting::with_hint` and `Setting::check` for a checkbox with a
  visible, accessible explanation. `inputs::check` keeps its existing signature.
- Use `inputs::Setting::switch` for immediate preferences. The labelled
  switch exposes its state and optional explanation in AccessKit.
- `Choices::pages` switches between vertical tabs and a combo box as
  space changes. The selected page and keyboard focus survive resizing.
- `Choices::with_hint` shows localised help under a combo box and supplies
  its accessible description. Pass `None` to clear both.
- On macOS, Command+full stop cancels an open combo box and restores focus.
  Handle the dialog shortcut after the fields to receive the next press.
- `Choices::radio_wrapped` fits options on a row and wraps at the available
  width. The group keeps one Tab stop and its original arrow key order.
- `Notice::show_actions` groups independently operable answers under a
  localised name and returns the selected key. Use `focus_first()` for an
  explicit focus request.
- `status::Queue::show_toast` displays one update at a time with a close
  action and a host-defined timeout. Hover and focus pause the timer.
  `focus_toast()` moves focus to the close action.
- `progress::show_task` separates the accessible task name, localised
  progress text and numeric percentage. Pass a fraction as for `progress::show`.
- Use `Item::disabled_with_tooltip(reason)` for a localised menu explanation
  on hover or focus. Pair it with `Bar::focus_disabled()` for keyboard access.
  AccessKit retains the description while the tooltip is closed.
  `Item::disabled_with_reason` continues to show the explanation inline.
- `Bar::without_pointer_preselection` lets menus wait for a deliberate
  choice after a click or touch. `Bar::context_menu_for` keeps the input
  source when opening at a table row or a canvas position.
- `Collection::cell_navigation` moves focus between table cells without
  changing row selection. `with_row_name` lets the host name each row from
  its non-blank values. Rows and focused cells expose the projected count.
- Place a labelled marker in a bounded preview with `inputs::PositionPreview`.
  It exposes two named, keyboard-accessible axes and reports tentative edits,
  final proposals and cancellations separately.
- Use `Slider::show_phased` for distinct live previews, a final decision on
  release and explicit cancellation. Opt into `seek_on_press()` to start
  dragging anywhere on the track. Existing `Slider::show` calls remain valid.
- `Scale::with_step_aligned_pages` rounds a slider's page jump to whole
  steps for the keyboard, track clicks and accessibility services. The
  default remains a tenth of the range or one step, whichever is larger.
- Pages using `web/tokens-radio.css` can set
  `data-flieder-forced-colors="system-screen"` on the root to map colour
  variables to system colours only for System on screen. The `print` or
  `paper` radio group can select any of the four fixed palettes independently.
  Light print uses the white panel as its page surface. Browsers can
  still override rendered colours in every mode.
- Choose A4 portrait or landscape independently of the screen and print
  palettes in the [offline print example](web/print.html). Pages using
  the two web styles opt in with `data-flieder-page="a4"` on the root.

### Fixed

- A visible last row keeps its focus in view after sorting when the
  viewport contains a partial row.

### Migration

- Pin `flieder-design`, `flieder-i18n` and `flieder-egui` together at 0.5.0.
  Keep egui 0.38.1, the existing features, catalogues and theme documents.
  Follow the [host checks](docs/design/verification.md#flieder-ui-050)
  before adoption. The web styles ship separately from the Rust packages.

## 0.4.1

### Added

- Call `Bar::focus_disabled()` to include disabled commands in menu
  navigation. Use `Item::disabled_with_reason` to show a localised
  explanation in the menu and its AccessKit description. Disabled
  commands remain unavailable and are skipped by default.
- Use `Bar::context_menu_outcome_at` to distinguish an open menu from
  dismissal or a choice. Clear its target and call
  `navigation::close_context_menu` before switching workspaces.
  `Bar::context_menu_at` still returns the optional event.

### Fixed

- Keep one Tab stop for a responsive menu bar and return focus to the
  previous control after keyboard or pointer entry. Only an uninterrupted
  left Alt press and release toggles the bar alongside F10.

### Migration

- Pin all three public crates at 0.4.1. The Rust minima, egui 0.38.1,
  egui_tiles 0.19.0, features and theme format are unchanged.
  Follow the [host checks](docs/design/verification.md#flieder-ui-041)
  for access keys, focus and context menus.

## 0.4.0

### Added

- Read and edit [schema 2 themes](docs/portable-themes.md) with
  `ThemeDocument`. Keep four common palettes under one profile ID.
  Register typed validators with `ThemeRegistry` and preserve unknown
  optional application data when saving.
- Give each product or plug-in a [versioned Fluent catalogue](docs/fluent-extensions.md)
  with its own fallback languages and corrections using `CatalogueExtensions`.
  Apply in-memory corrections with `Loader::correction_source`.
- Enable `tiles` independently of `dock`. Use `tiles::hosted` for custom
  headers and splitters or `tiles::behaviour` for fixed panes. The
  `flieder_egui_integrations::tiles` imports remain available in Studio.
- Use `Bar::panel_tabs` to report a drag by stable key and `Bar::focus_item`
  to restore focus. The host manages window changes and F6 order.
- Use `Bar::responsive_menu_bar` to wrap titles or scroll them horizontally
  while reserving space for fixed controls and a complete work target.
- Drive table, list and tree selection with `Collection::show_external`.
  Handle focus, selection, toggle, range and removal requests by object
  key. Place a row menu with `Bar::context_menu_at`.
- Show five read-only states with `density_picker::preview` and
  `segmented::preview`. Select and illustrate options independently
  without moving keyboard focus. Keep `show` for interactive controls.
- Reserve accessible host controls above work-area dialogs with
  `protected_surface::show`. Fit two independent actions with `pair` and
  up to three translated captions per action. The host handles activation
  and release. Ordinary commands retain their modal interaction rules.

### Fixed

- Keep long combo values and their lists inside small windows at large
  text sizes. Type a prefix or use Home and End to preview an option.
  Assign an Alt shortcut with `Choices::access_key`.

### Migration

- Pin all three public crates together at 0.4.0. Keep egui 0.38.1,
  egui_tiles 0.19.0 and the Rust minima of 1.99 for design and Fluent
  and 1.100 for the adapter. See the [host checks](docs/design/verification.md).
- Schema 1 themes remain readable. Export schema 2 to a separate file
  and keep the original for 0.3.0 readers. The complete portable document
  must fit 512 KiB. Preserve the active profile if validation fails.

## 0.3.0

### Added

- Load and validate a personal TOML palette for all four modes with the
  optional `theme-file` feature. Choose named packs, diagnose duplicate
  IDs, preview accents and reload a pack without changing its ID. Use
  `ViewTheme` for independent views, pop-ups and modal content. Studio
  also applies personal colours to the embedded document.
- Load local Fluent files and whole-entry corrections via `Catalogue::loader`.
  Inspect file and line information, including inherited attributes.
  Configure NUMBER and shared labels independently. Existing constructors
  keep their integrated behaviour.
- Use `DensityPreference` and `density_picker::show` for saved control sizes.
  Use `segmented::show` for numeric levels and counted filters, `Action::toolbar`
  for compact commands, `Field::search` for searches and `ControlLayout`
  for measured targets. Install host fonts with `typography::install_host`.
- Navigate virtual lists, tables and trees by stable object keys. Use
  named inputs, choices, numeric fields and sliders. Reach tabs, menus and
  tools through shared overflow. Enable `dock` for fixed panel groups and
  `icons` for 47 Tabler outlines. Retain the artwork licence.
- Add localised shortcuts, destructive commands and opt-in first-press
  activation. Reserve priority controls above scrollable tasks. Keep
  status updates ordered, short captions fully named and long messages
  accessible in a separate scroll area. Use `SymbolInk::resolve` for
  local contrast behind host artwork.
- Respond to system text, caret and motion changes independently of the
  palette. Distinguish an unavailable scheme from no preference and
  compensate for text scaling already included in display DPI.
- Switch web themes with native radios without JavaScript. Choose print
  appearance and page orientation. Use the new A4 landscape masters and
  examples for reports, references, guides, mechanical drawings, circuit
  diagrams and connector overviews. Existing paper sizes remain available.

### Changed

- Violet is the greluc default. Preserve user packs and saved preferences
  when migrating. Apply the full palette with `appearance::complete`.
  Use `ControlColours` for separate link, outline, focus, selection and
  button roles. Mark selected content with `selection::row`.
- Automatic sizing retains Touch on hybrid and unknown devices. A precise
  pointer permits explicit Compact or Comfortable on hybrids. Compact
  standard actions reserve 32 points. Remove fixed button sizes, remeasure
  cached rows and update the token and component stylesheets together.
- Pin all Flieder crates together at 0.3.0. Keep egui 0.38.1 and the existing
  Rust minima of 1.99 for design and Fluent and 1.100 for the adapter.

## 0.2.0

### Added

- Use the greluc brand handbook, portable DTCG tokens, CSS gallery, Tabler
  icons and email signatures across projects. Adopt the violet palette
  with `Palette::brand` or `appearance::brand`. Existing colour APIs remain
  available for migration and external hosts.
- Create presentations, reports, technical references and user guides in
  four appearances with editable Office, OpenDocument and HTML templates.
  Start engineering drawings in TechDraw, DXF or Draw with A4 and A3 proofs.
- Use `Field` for labelled editors, `responsive::panes` for reflow,
  `dialog::preview` for inspection and `status::show` for pending work.
  Translate `egui-busy` in host catalogues and key lookups by message ID.
- Try plots, tables, SVG icons, docks, tiles and a native WebView in
  Studio. The optional integration package is available from source.

### Changed

- Remeasure touch and hybrid layouts for targets of 48 logical points,
  up from 44, with a 12-point gap. Use `Density::for_input` for simultaneous
  inputs and `Viewport` to fit related work areas. Disabled actions use
  a dashed outline and retain full text contrast in the greluc style.
- Start interactive surfaces in System. Use Dark without a colour signal
  and for fixed editions. Choose the light handbook or drawing proofs for
  paper. Set `data-print="light"` on the HTML root for a light paper copy.

## 0.1.0

### Added

- Choose a personal or team profile, an accent and one of four desktop modes.
  Validate custom colours and surfaces in the dependency-free `flieder-design`.
- Load shared labels and application resources with the `flieder-i18n` Fluent
  runtime, including language fallback, attributes and plural forms.
- Use `flieder-egui` with egui 0.38.1 for accessible actions, wrapping live
  notices, progress and keyboard selection of themes and modes. Enable
  `fluent` and `noto-sans` for translated labels and the common UI family.

### Fixed

- Text selection remains legible in all four modes. Install the text edit
  provider with `appearance::install` to separate focus and selection.
- Selected toggles retain their contrasting fill when button frames are hidden.
