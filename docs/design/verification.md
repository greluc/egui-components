# Verification and migration

## Browser input in Rust

For the [browser adapter](../../crates/flieder-web/README.md), verify
a single module in the host, keyboard operation and localised values
before and after a touch. Check multiple roots and drop the binding
when unmounting. For [standalone pages](../../web/README.md#resolve-control-size),
open the exported HTML offline. Repeat with WebAssembly missing or blocked
and with device queries denied. Confirm that Automatic uses desktop sizes
in each fallback and Compact remains available where a picker is present.
Check hardware changes and screen-reader output separately on the device.

## Flieder UI 0.12.0

Pin all direct Flieder dependencies to `=0.12.0` together after publication.
Update the host lockfile. The minimum Rust versions, egui 0.38.1, feature
flags and theme schemas are unchanged. For earlier upgrades, also follow
the [0.11.3 checks](#flieder-ui-0113).

- Load each [named catalogue](../../crates/flieder-i18n/README.md) with its
  corrections and extensions. Check `Error::Source` at `Loader::finish` as
  well as when adding a file. Show the supplied path, line and pattern ID.
  Report `ExpansionLimit` once with its byte count and `ReferenceCycle` as an
  import error. Keep the active catalogue until the replacement succeeds.
  Check missing references separately during formatting.
- Check personal high contrast in both modes. Keep the marker's ink and
  fill together and preserve the error text. Measure short labels with
  `Badge::width` in the active view. Confirm focus, accessible names,
  wrapping and right-to-left layouts at 100–200% with the host's fonts.
  Repeat with brand, personal and forced colours.
- Update the token sheet and [web status styles](../../web/status.css)
  together where neutral feedback is used. Inspect the
  [status examples](../../web/status.html) with the keyboard and with
  forced colours. Restore the previous pins, lockfile and web assets
  together to roll back.

## Flieder UI 0.11.3

After publication, pin all direct Flieder dependencies to `=0.11.3` together
and update the host lockfile. The public API, Rust minimum versions, egui
0.38.1, feature flags, theme files and language catalogues stay the same.
For upgrades from before 0.11.2, also follow the [0.11.2 checks](#flieder-ui-0112).

- Keep the same [details view and collection state](workspaces.md#budget-space-for-a-list)
  and stable object keys across redraws. A host that compensates for lost
  focus or scroll position should remove that correction and repeat its
  window tests.
- Open a filtered tree item by pointer and an unfiltered last item with
  End and Enter. Scroll the preview, refresh the data and return with
  Enter. Check the same selection, active descendant and position within
  one physical pixel, including after resizing. The next arrow key should
  move the cursor immediately. Repeat with a table cell and an assistive
  click. If the item disappears, check the enabled details command has
  focus and remains visible.
- Test the smallest window at 100–200% in each input density. Confirm
  native screen-reader output separately. To roll back, restore the
  previous pins, lockfile and any host correction removed during adoption.

## Flieder UI 0.11.2

After publication, pin all direct Flieder dependencies to `=0.11.2` and
update the host lockfile together. The Rust API, minimum Rust versions,
egui 0.38.1, feature flags, theme files and language catalogues stay the
same. For earlier releases, also follow the [0.11.1 checks](#flieder-ui-0111).

- For [HTML publications](../../documents/site/README.md#reuse-headings-and-tables),
  take `documents/site/publication.css` and the matching `web/tokens.css`
  or `web/tokens-radio.css` from the same tag. Cargo updates leave these
  host assets untouched. Rebuild offline copies and remove local table
  paper overrides that duplicate the shared palette.
- Run the [Nu Html Checker with CSS checking](../../web/README.md#reproduce-the-checks)
  on the assembled pages and styles. Check system colours and an explicit
  choice opposite to the system. Print both A4 orientations in all four
  modes with a different screen choice. Light alternates white and
  `#F4F6F7`. In high contrast, dividers distinguish rows on one surface.
- To roll back, restore the previous dependency pins, lockfile and
  matching styles together.

## Flieder UI 0.11.1

After publication, pin all direct Flieder dependencies to `=0.11.1` and
update the host lockfile together. Keep egui 0.38.1, the existing Rust
minimum versions, features, themes, fonts and language catalogues. Hosts
upgrading from older versions also need the [0.11.0 checks](#flieder-ui-0110).

- Check [notices and commands](egui.md#bidirectional-notices-and-actions)
  with Arabic, Persian, Hebrew and a left-to-right control. Compare the
  rendered word positions with the original logical announcements and
  names in all four modes. Use [the standalone helpers](../reading-editors.md#standalone-headings-and-labels)
  for direct headings and labels. Check paragraph breaks, mixed text, keyboard
  activation and copying both a word and a complete message. Verify
  native speech separately with each supported reader.
- Scroll [workspace tabs](navigation.md) at both edges with the wheel and
  keyboard. Check a narrow window at 100% and 150%, with and without icons.
  Confirm the active tab is reachable and the full title is present on
  hover and in the accessibility tree.
- To roll back, revert any use of the optional standalone helpers and
  restore the previous pins and lockfile. Theme files remain compatible.

## Flieder UI 0.11.0

Pin every direct Flieder dependency to `=0.11.0` and update the application
lockfile. Keep the existing features, font provider, personal themes and
translations. The design core and Fluent still support Rust 1.99. The
adapters require Rust 1.100. Keep egui 0.38.1. When upgrading from an
earlier release, also apply the [0.10.0 checks](#flieder-ui-0100).

- Scroll panel tabs at both edges. Check the visible caption, full tooltip
  and accessible name beside the panel menu. Move focus with the keyboard
  and confirm that the active tab and the menu remain reachable.
- For a fixed gap beside a [host mark](workspaces.md#combine-a-mark-navigation-and-commands),
  use `NavigationHeader::mark_gap`. Test with and without the mark at the
  row break in each density. Reserve only the command group and its gaps.
- To [open details below a filter](workspaces.md#open-details-below-a-filter),
  opt into `InspectorPlacement::Top`. Check that the view scrolls only on
  opening. Scroll manually and return with Enter to the original list item.
  Leave the default `Reveal` in place to keep a visible return command still.
- To roll back, remove uses of the two optional APIs and restore the
  previous dependency pins and lockfile together.

## Flieder UI 0.10.0

After registry publication, pin each direct Flieder dependency to
`=0.10.0` and update the application lockfile. Rust 1.99 supports the
design core and Fluent. Both adapters need Rust 1.100. Keep egui 0.38.1
and the existing font provider. When upgrading from before 0.9.0,
also follow the [Design D checks](#flieder-ui-090).

- Refresh built-in palette copies and both CSS exports. Test the violet
  marker on the revised dark selection and keep saved personal accents,
  system colour pairs and safety surfaces intact.
- Remeasure labelled tabs, commands and host marks after a language,
  scale or icon change. A text tab reserves no icon space. Use
  [one viewport per short pane](workspaces.md#fit-a-short-pane) and
  retain the table ID, columns and state through narrow layouts.
  Let Flieder paint the full panel header including its menu.
- For a Rust browser host, add [flieder-web](../../crates/flieder-web/README.md)
  to the wasm32 target and run the [input checks](#browser-input-in-rust).
  For offline HTML, replace `web/input.js` and regenerate embedded copies.
- Use the [print roles](../../documents/README.md#spacing-and-tables) for
  ordinary documents and the [sheet title](../../drawings/README.md#calibrated-sheets)
  for full-size drawings. Verify margins and scale at actual size.
  Use the [shared CSS](../../documents/site/README.md#reuse-headings-and-tables)
  for existing HTML. Include `article.css` when copying a complete article.
- To roll back, detach any web binding. Remove calls to the new APIs
  and restore the previous dependency pins, lockfile, built-in profiles
  and assets as a set.

## Flieder UI 0.9.0

Upgrade all direct Flieder dependencies to `=0.9.0` together after registry
publication. Keep egui 0.38.1, the existing features and font provider.
Rust 1.99 supports the core and Fluent. The adapter needs Rust 1.100.
When upgrading from 0.7.0 also apply the [0.8.0 checks](#flieder-ui-080)
to the new version, especially the single allowance for action outlines.

- Use [Design D](../adr/0012-design-d.md) for factory profiles. Keep
  theme IDs, portable documents and application extensions intact.
  Update bundled defaults, the `nav-marker` token and web assets together.
- Pass current capabilities to `DensityPreference::resolve` and the size
  picker. Remove host fallbacks that treat unknown input as touch.
  Follow the [size matrix](density.md) and include `web/input.js` in
  web distributions that detect devices.
- Use `Action::default_button` independently of visual emphasis. Route
  `Event::RequestConfirmation` to the host before executing a command.
  Pass `None` to `Number::read_only` for a missing reading.
- To roll back, remove calls to the new APIs and restore the previous
  pins, lockfile, supplied profiles and reference assets as a set.
  Preserve user themes and saved choices.

## Shared workspaces

Check the [desktop and web examples](workspaces.md) against the same
revision as the host. Repeat these checks with the registry packages.

1. Compare `Palette::roles()`, JSON and both token sheets with
   `node tokens/check.mjs`. Replace supplied defaults and offline copies
   together. Preserve theme documents, personal choices and original keys.
   Test a custom violet seed separately from the named preset, then repeat
   with dimming, forced colours and reduced motion.
2. Check the [native example](workspaces.md) and [browser suite](../../web/tests/workspace.cjs).
   Verify the separate idle, hover, pressed, focused and disabled states.
   Check menu opening, selected tabs and cell focus together. Exercise
   Tab, arrows, F10, left Alt, AltGr, F1 and Escape, pointer and touch.
   Recheck native window switching and screen reader output on the target OS.
3. At 1280 × 900, 800 × 600 and 400 × 300, switch locale and resize
   mid-edit. Check text up to 300% and two device pixels per point.
   Verify 36/8 for the desktop default with precise or unknown input,
   including a stored Touch choice. Check 48/12 for confirmed touch and
   automatic hybrid input. Test the first contact, removal and reconnection.
   Check 32/6 for compact actions, toggles and
   search and 28/6 for remaining compact targets.
4. Retest each host's data adapters, fonts, translations, real stored
   palettes and protected targets. Confirm the full labels and values
   in the accessibility tree. Simulate safety commands without hardware.
   Reject any snapshot update that covers a clipped action or lost focus.
   Preserve the old dependency set and export set for rollback.
5. Change from pictures to rows and the data sheet, select a new record,
   filter the collection and return from the narrow inspector. Verify
   the selection, search and keyboard focus. Open a dialog and confirm
   that ordinary navigation in the reserved strip is disabled while
   independent protected targets remain usable.

### Workspace contrast

Use opaque sRGB and compare before rounding. Text includes ordinary,
secondary, link and three status inks. Each minimum covers canvas, header,
panel, control, selection and plot. The final column includes both the
resting and hover edges. Frame, divider and grid are decorative.

| Mode | Text | Functional border | Focus and marker | Action edge |
| --- | ---: | ---: | ---: | ---: |
| Dark | 5.68 | 3.33 | 7.23 | 9.19 |
| Light | 4.90 | 3.15 | 8.70 | 8.37 |
| Dark high contrast | 7.27 | 18.50 | 11.26 | 18.50 |
| Light high contrast | 7.96 | 17.49 | 10.72 | 17.49 |

For the primary label, rest, hover and press measure 11.81∶1, 13.37∶1
and 9.29∶1 in Dark. In Light the values are 12.68∶1, 10.16∶1 and
15.94∶1. The two high contrast modes give 13.29∶1, 10.16∶1 and 15.94∶1. The focus ring has its own gap. Recompute
contrast against the actual surrounding surface for every host override.

## Flieder UI 0.8.0

Pin all direct Flieder crates to `=0.8.0` together. Keep egui 0.38.1 and
the host's existing features. The theme format, palette and font assets
are unchanged. Run the [palette checks](#violet-and-lime) for personal
themes and system colours when changing the host's integration.

1. Remove manual border compensation from calls to `Action::width`.
   [Measure and draw](../action-layout.md) with the same profile. Check
   exact fits and narrow rows after changing focus or language. Review
   reference images for moved commands and the resulting table position.
   Tab through every command in a low dialog and back to the opener.
2. Adopt [shared label columns and editor targets](../fields.md) one form
   at a time. Exercise selection replacement, rejected input, IME and
   focus recovery. Remove private editor ID lookups and avoid trimming
   the whole string after insertion.
3. Exercise [weighted tables](collections.md#divide-the-width-and-describe-selection)
   with the host's selection and sort order. Check that the selected
   row, active cell and context menu still identify the same object.
4. Check [reading columns and suggestions](../reading-editors.md) with
   long text. Test [playback and sliders](../tracks.md) with the shortest
   supported interval before retiring local keyboard handlers.

Keep the previous manifest and lockfile. To roll back, revert calls to
the new APIs and restore the 0.7.0 pins, host measurements and references
together. Keep the user's theme and language settings.

## Violet and lime

For the 0.7.0 release, pin all direct Flieder dependencies to `=0.7.0`. The greluc
preset follows [decision 0009](../adr/0009-lime.md). Repeat the
[0.6.0 checks](#flieder-ui-060) and verify the host colours below.
To roll back, restore the 0.6.0 pins, lockfile, assets and bundled
palettes together. Preserve personal packs and their saved IDs.

1. Keep the preset identity or original document. Compare the default,
   a personal violet seed and a pack with explicit surfaces in all modes.
   Check the [native captures](integrations.md#reproduce-the-evidence).
2. Update only bundled palettes that mirror the brand. Compare all 13
   roles, recompute contrast on every host surface and check both sides
   of focus rings. A white inner edge on lime needs a darker colour such
   as the action label. Review screenshots before accepting new references.
3. Rebuild the exported tokens and assets together. Check headings on
   light backgrounds, lime on violet and system colour overrides.

The local checks covered Windows egui and WebView2, the three browser
engines, handbook and document PDFs, Office templates and drawing proofs.

### Colour checks for 0.7.0

The minima below use the unrounded sRGB values exported from the four
brand palettes. Each column reports the lowest ratio on the canvas,
panel, control and selection. Text includes the primary and secondary
labels, links and all three status inks. Values are rounded for display.

| Mode | Text | Border | Focus |
| --- | --- | --- | --- |
| Dark | 4.66∶1 | 3.62∶1 | 4.77∶1 |
| Light | 4.95∶1 | 5.35∶1 | 6.11∶1 |
| Dark high contrast | 7.18∶1 | 18.29∶1 | 7.32∶1 |
| Light high contrast | 7.42∶1 | 16.29∶1 | 7.81∶1 |

In Chromium, Firefox and WebKit the primary label on lime and the
hovered selector edge on the violet masthead each measured 9.53∶1.
The disabled primary label measured at least 11.97∶1. The
[gallery](../../web/tests/gallery.cjs) checks the focused primary action
at 1280 CSS pixels with 100% font size and at 320 with 150% and 200%.
The [slide checks](../../presentations/test_slides.cjs) cover controls
and table rules in both the linked and self-contained presentations.
High contrast uses two-pixel edges.

### Personal themes

An isolated host check found two equality tests pinned to the earlier
brand. The host also relied on the brand's error colour as a fallback
on custom hover surfaces. The saturated red works on the default surfaces
but falls short on a medium grey. The host trial checks a personal error
colour when no inherited error text colour passes. It retains the full
contrast checks. With that change and the four bundled defaults updated,
the host passed all 71 theme tests. The review covered the form, controls,
dialog, menu, table, notification and context menu. Personal packs stayed
unchanged.

Physical print, screen readers and native macOS and Linux rendering
remain separate acceptance checks.

## Flieder UI 0.6.0

Pin all direct Flieder dependencies to `=0.6.0` together and repeat the
[0.5.1 checks](#flieder-ui-051). Keep egui 0.38.1, egui_tiles 0.19.0 and
the existing Rust minima. Themes and Fluent catalogues use the same formats.

1. Test [host-managed forms](inputs.md#fields-in-a-host-managed-window)
   with keyboard, pointer and assistive activation. Keep Enter in an open
   list and check the return focus when the trigger has disappeared.
   Use `Edit::show_response` to distinguish submission from validation.
2. Check both Tab directions at large text sizes, including the complete
   focus ring. Compare field previews with the system palette and reduced
   motion. Remove any duplicate focus or hover decoration in the host.
3. Exercise key release, cancellation and window focus loss before binding
   a shortcut. Verify distinct accessible names in repeated rows and check
   that a missing meter value is distinguishable from zero.
4. Verify whole and fractional progress, separate numeric drafts and units,
   and stable row identities after filtering and sorting. Repeat with a
   native screen reader. Check the announcements in the host language.
5. Review [context menus](navigation.md) with the actual application
   catalogue. Open near each edge, scroll with a wheel and use End to
   reach the final command. Verify the named menu bounds at both 100%
   and 150% scaling. Review changed reference images before accepting them.
6. If a second key should cancel recording, select
   `ShortcutField::overlap(KeyOverlap::Cancel)` with `show_on_release`.
   Confirm the old binding survives both release orders and that a fresh
   recording still works. Existing callers retain the first key by default.
7. For [desktop composition](../../crates/flieder-egui/README.md#desktop-composition),
   remeasure wrapped groups and report rows after changes of language,
   font or width. Verify independent row actions and preview input. Use
   `Count::percent()` for translated whole percentages and check that
   progress below the total never announces completion.

To roll back, remove uses of the added APIs, restore the 0.5.1 pins and
lockfile, and repeat the menu checks. No stored data conversion is required.

## Flieder UI 0.5.1

Pin all direct Flieder dependencies to `=0.5.1` together. Keep the
[0.5.0 checks](#flieder-ui-050), features, toolchains and existing files.
For long disabled command explanations, supply translated help and close
names with `Bar::reason_actions`. Test F1 and the help button in both menu
types, scroll to the final line, then check focus and arrow navigation
after Escape and Close. Check a short reason and an entry without a reason.
Repeat with enlarged text, the host palettes and a native screen reader.

To roll back, remove calls to `reason_actions`, restore all three 0.5.0
pins and the previous lockfile. Long tooltips may be clipped again.

## Flieder UI 0.5.0

Upgrade the three direct Flieder pins together after checking the registry
archives. Keep the existing features, egui 0.38.1 and egui_tiles 0.19.0.
The Rust minima remain 1.99 for design and localisation and 1.100 for
the adapter. Keep the [0.4.1 checks](#flieder-ui-041). There is no theme
file or Fluent catalogue migration.

1. Exercise [forms](form-dialog.md), [shortcut recording and search](shortcut-settings.md)
   and [settings and feedback](settings-and-feedback.md) with the host's
   translations. Verify cancellation before dispatching shortcuts. Handle
   `NumberEvent::Cleared` separately from zero in optional fields.
2. Keep the current mode when [a profile is confirmed again](choice-popup.md#profile-hints-and-repeated-choices).
   Check both descriptions and focus after Command+Period on macOS.
3. Choose [tooltip or inline reasons](disabled-commands.md). For menus
   that wait for an explicit pointer choice, preserve the input source
   with `context_menu_for`. Retest [table focus and row names](collection-selection.md#cell-navigation-and-row-names)
   after sorting, filtering and changing workspaces.
4. Check [position previews and slider decisions](inputs.md#position-previews-and-reversible-sliders)
   against the last committed value. Verify page jumps, progress text
   and control names in the accessibility tree.
5. For offline pages, adopt the [web styles](../../web/README.md)
   separately. Test the screen palette, print palette and both A4
   orientations with the host's own print engine.

Run the [public examples](shortcut-settings.md) and `cargo run --locked -p flieder-egui --example position_and_slider`.
Check physical input, speech, text composition and high contrast on each
supported platform. To roll back, revert the new calls and restore the
tested 0.4.1 pins, lockfile and previous web styles.

## Flieder UI 0.4.1

Keep the [0.4.0 checks](#flieder-ui-040). Pin all three public crates
to 0.4.1 and retain the host's existing features. The menu APIs require
no additional feature. Use the same theme documents and catalogues.

1. Forward explicit left Alt press and release events or use F10.
   Verify [one Tab stop](navigation.md) in both directions. Check that
   Escape returns to the editor after a pointer click or an access key,
   including after scrolling and resizing.
2. Opt into [focus on disabled commands](disabled-commands.md) where
   applicable. Check the visible reason and its accessible description.
   Activation must leave the menu open without dispatching a command.
3. Keep the original [row menu target](collection-selection.md) only
   while the menu is open. Close the menu before a workspace switch.

Run `cargo test --locked -p flieder-egui --test menu_keyboard --test disabled_commands --test context_menu --test responsive_menu`.
For rollback, revert calls to the new APIs and restore the host's
tested 0.4.0 pins and lockfile. Check native assistive technology and
physical input on the installed host.

## Flieder UI 0.4.0

Review the [release changes](../../CHANGELOG.md#040) and test the
features used by the host. For native panels with an existing window
manager, use the [hosted tiles comparison](tiles-comparison.md).
Check [menu space and panel focus](navigation.md), [gallery states](density.md#gallery-previews),
[input changes](input-switching.md) and [protected controls](protected-surface.md)
in each viewport. Test [long choices](choice-popup.md) and
[external selection](collection-selection.md) with the host's data.

Run the [profile and catalogue checks](portable-acceptance.md) before
adopting the [new schema](../portable-themes.md). Keep the original
profiles, application preferences and lockfile for rollback. Compare
the verified [release packages](../release.md) against the same cases
before switching a product to the new pins.

## Flieder UI 0.3.0

See [host acceptance](host-acceptance.md) for the 0.3.0 changes
based on 0.2.0, including native size comparisons, the input and system
report matrices and the isolated consumer checks.

## Initial implementation

The working version starts from Flieder UI 0.1.0 at
`9977f5d16864e38b60c75cf1c193750b0c0a655acdfa3f83cc7f51e23211f12a`.
The checks ran on Windows. The following signed commits identify the initial implementation.
The handbook, the dark publishing defaults and the repository guides follow separately.

| Area | Revision |
| --- | --- |
| Core and portable tokens | `9c4ddaf1c5a68ed95c87e74234e720be902c57b1a0555372d0de1c9ebf2d7acb` |
| Adapter and native integrations | `1b551698f4448278da92c98609c293493d334ff47af1468dd3897e5298224195` |
| Drawing masters | `af90106abffd9e7dca34ee544e6dc56bd3b945c981b922a74afd2e2dbae74e75` |
| Gallery and publication formats | `4930211a2c739bc6790d52b2fcbae9533383372b1fdddd1ab3c7fa93f29a9b0c` |

Record the complete signed revision with the release run. These checks
establish individual behaviours and format interoperability. They cannot
establish the accessibility of an application using the system.

## Existing consumers

Comparisons used local copies or read-only inputs. Keep assets, product
commands, translations, native integrations and eligibility rules in their
own repositories. Test the greluc default separately from users' saved
choices. [Personal themes](personal-themes.md) remain available during
migration. Record gaps before switching any affected component.

| Consumer and source revision | Actual comparison | Migration and outstanding evidence |
| --- | --- | --- |
| AnotherCrewLink · `39cf7d8deb162f32f09c9a5642d51edf367b4cfc031bbd3aa41b639249062cb5` | 38 tests in the isolated `acl-interface` suite, including its 37-language labels, egui states, palette and accessibility checks. | Preserve named choices, typed intents and stored settings. Verify the installed desktop and overlay, device and audio paths, Slint delivery, fonts and spoken order. |
| P4KX · `2d67a079ab9e4e8c469624ec58138ef676450bf4` | Four profile fixture tests plus strict Clippy. German and English Fluent, plural and number handling, the orange fallback, keyboard pickers and notices in AccessKit. | Migrate orange UI and native frame together. Preserve logo, archive workflow and number formatting. Increase mixed-input targets and measure each control. |
| Spurwerk · `edb699c39ed187fbf284f584a6e22070ce1453d2048eb20cacc92a01c943e410` and an isolated working copy | All five packs, personal overrides, settings, two catalogues, control states and simulated system colours. See [measurements and exceptions](personal-themes.md#spurwerk-acceptance). | Repeat with a released dependency in the application. Check the real system override, independent windows, safety controls and canvas alternatives. |
| Tallyline · `46a27e605d08771227b1a6ee841bf2f253386edf` | 22 German and 22 English resources. Resolved `action-close` and all shared keys. Four sets of existing canvas, panel and text from its egui tokens combined with Flieder and checked for contrast. | Migrate Sky and slate UI. Preserve verification order, signed changes, the test indicator and mono data. Map the saved dark contrast key and add light contrast through a reviewed schema change. |

To repeat the comparison, export each exact revision to an isolated build
directory. Point its copied dependency declarations at the three development
crates and keep its existing egui version. For AnotherCrewLink run
`cargo test --locked -p acl-interface --tests` on the isolated fixture.
For P4KX run the `profiles` integration test from its profile-check manifest.
For the two catalogue checks, pass every FTL source for one locale together
to `Catalogue::try_new`. Check the product key and all `Message::ALL`
labels, then repeat for the other locale. For Tallyline copy the three
original surface roles onto `Palette::brand(mode)` and call `validate`.
For Spurwerk run the [complete role mapping](personal-themes.md#spurwerk-adapter). Repeat
within the complete product before switching themes. Keep the application
checkout and its pinned dependency unchanged throughout evaluation.

## Tested surfaces

The [0.3.0 implementation](host-acceptance.md) passed formatting and
both Clippy configurations on Windows with Rust 1.101.0. The workspace
passed 151 tests with default features and 177 with all features. The
adapter passed eight default documentation tests and the workspace
passed 13 with all features. Rust 1.99.0 passed 51 core and localisation
checks by default and 53 with all features. The full workspace passed
the Rust 1.100.0 check for all targets and features. These sets overlap.
WebView2 reported the expected canvas, text and accent for all four modes
and two personal accents within Dark. All six Studio captures and three
current control sizes matched the stored PNGs byte for byte.

| Area | Evidence | Still required for a product release |
| --- | --- | --- |
| Rust API | [Required checks](../../CONTRIBUTING.md) on Windows, default and all features, docs and minimum compilers. [Headless tests](../../crates/flieder-egui/tests/) cover roles, state changes, errors, focus, selection, progress, disabled controls and long wrapping labels. | Linux CI, consumer-specific packages, native fonts and assistive technology. |
| Native renderer | [Windows Studio evidence](integrations.md#reproduce-the-evidence) for all modes, 150% scale, wgpu and a WebView2 message from the local page. | Runtime tests on Linux and macOS, real mixed input, operating-system colour overrides, focus through the WebView and actual speech. |
| Browser | [Offline tests](../../web/tests/gallery.cjs) with Node.js 26.15.1, Playwright 1.66.1 and axe-core 4.14.1 on Chromium 161.0.8219.4, Firefox 162.0.1 and WebKit 27.2. Widths 320, 390, 600, 768, 840, 1024, 1440, 1920, 3840 and 5120 CSS px across four modes. Touch emulation, long mixed input, language changes, validation, modal and reset. RTL and 200% plus spacing overrides at 320. Chromium adds pointer press, print, appearance preferences, forced colours and axe-core A/AA rule checks. | Real devices, actual 400% browser zoom, screen magnifier, keyboard-only and switch operation, assistive technology, CJK and RTL review by fluent readers. |
| Appearance | Tested live system changes, missing colour scheme, explicit choices and PDF defaults. [Publication tests](../../web/tests/print.cjs) cover screen and print in three engines, including reading without scripts. Both handbook editions passed structure and colour checks. The twelve original light drawing PDFs retain their print proofs. All eighteen screen and paper pairs have matching geometry. | Check platform overrides, print settings and rendering with actual recipients. |
| Gallery downloads | Checked 263 download targets and six local HTML articles, including all drawing formats and both document orientations. Compared both HTML signatures with plain text and checked their mail links. Loaded the standalone slide deck with the network offline in all three engines. | Test actual client import, mail delivery and distribution paths. |
| Media | [Handbook](../../brand/README.md), [documents](../../documents/README.md), [HTML and XML](../../documents/site/README.md), [slides](../../presentations/README.md), [drawings](../../drawings/README.md) include format-specific checks. | Word and PowerPoint application tests, accessible PDF and office reading order in real readers, physical print and projection. Test the [signature](../../email/README.md) in actual mail clients before deployment. |

## Acceptance script

1. Record OS, product and revision, renderer, viewport in logical and
   physical units, scale, installed fonts, language, assistive technology
   and input capabilities. Test all four appearances and changing platform
   settings while an edit is active.
2. Repeat a complete task from first load through empty, loading, failure,
   correction, confirmation and undo. Use keyboard alone, pointer, touch
   and mixed input. Include cancelling a press and completing a drag task
   without dragging. Verify stable names, roles, values and feedback.
3. Try a short landscape phone with the keyboard open, portrait phone, split
   tablet, laptop, scaled 4K monitor and ultra-wide display. Move a window
   across monitors. Repeat the [zoom and spacing cases](research.md).
   Record focus and target bounds, clipped items and the result of reflow.
4. On Windows check Narrator or NVDA, on macOS and iOS VoiceOver, on Linux
   Orca and on Android TalkBack. Record the words and ordering for labels,
   errors, progress, menus, modal entry and exit, sorted data and embedded
   pages. Compare visually and with the accessibility tree.
5. Check German, British English, pseudo-expanded copy and representative
   Arabic and Japanese input. Verify keyboard composition, direction, number
   and date entry, mixed-script cursor movement, copying and wrapping.
   Block each affected language until a proficient reviewer confirms the
   actual rendered and spoken result on the supported host.
6. Retain the steps, expected result, observed result, proof, reviewer and
   any outstanding limitation with the release decision. An untested
   platform or workflow remains open. Restore the last accepted resources
   and lockfile if a migration loses content, focus or control.
