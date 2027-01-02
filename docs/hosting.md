# Host integration

All Flieder applications use [design D](design/README.md) as the common
default. Prepare a resolved theme and catalogue at start-up and on each
change. The application owns the settings store, system signals, domain
colours and commands. Keep [personal choices](adr/0006-personal-themes.md)
available in every application.

Use egui 0.38.1. For evaluation, point all Flieder dependencies at the
same [local checkout](design/integrations.md#adoption). For registry
adoption, pin every direct Flieder dependency to `=0.11.3` once available.
Repeat the [migration checks](design/verification.md#flieder-ui-0113)
against those packages before accepting the updated lockfile.

## Typography

Use Noto Sans Regular and SemiBold in every desktop profile. If the host
already supplies the faces, use `typography::install_host` with their
registered names. Otherwise enable `noto-sans` and call `typography::install`.
Call `typography::apply` on each baseline style. Keep script fallbacks
and fixed-width data faces. Change the palette independently of typography.
Include the font licence in the distributed application. To evaluate
existing product fonts in isolation, pass both registered face names to
`typography::install_host`. Compare wrapping and fallback glyphs against
the common faces before adoption.

## Colour and geometry

Install `appearance::install(&context)` once per egui context alongside the
font setup. Start with `Preference::System` unless a choice is stored.
Call `preference.resolve(system, Mode::Dark)` whenever the system changes.
Keep the preference separate from the resolved result. Forced platform
colours take precedence. Use `Preference::resolve_report` for distinct
unreported and neutral schemes. Apply [system reports](design/system.md)
independently of the chosen colours. Resolve [control size](design/density.md)
with `DensityPreference::resolve` and simultaneous capabilities. Start
with `Capabilities::Unknown` and `Density::Comfortable`. Only a current
device report or direct touch may enable Touch. See
[input changes across windows](design/input-switching.md) for contact,
removal and the treatment of stale reports. Use `density_picker::preview` for independent
gallery states and `density_picker::show` for the live preference.
Before creating panels, apply the chosen style to each affected view.
Repeat on palette, mode, density or motion changes, including live reloads.
Pass the same palette to primary actions, notices and custom painting.
Read the [selection and focus contract](components.md#selection-and-progress)
before providing a custom text edit frame.

## Workspaces and commands

Follow [Design D](design/workspaces.md) for all application windows.
Keep the product identity, signal meanings and protected commands in
the host. Use a single selection key across cards, tables and data sheets.
Share the search, filters and pending edits across those representations.

1. Reserve [protected controls](design/protected-surface.md) before menus,
   toolbars and modal content. Keep approved labels, symbols, spacing,
   emergency colours and activation rules in the host.
2. Use `Bar::responsive_menu_bar` for text menus and `workspace::header`
   for project context and status. Distinguish [workspace tabs from local
   panel tabs](design/navigation.md#workspace-and-local-tabs). Keep stable
   keys across docking, detached windows and language changes.
3. Put frequent commands and at most one primary command in a
   [prioritised toolbar](design/navigation.md#allocate-commands-by-priority).
   Route `Event::RequestConfirmation` to the host confirmation flow. Recheck
   permissions before execution. Use the same route for shortcuts.
4. Choose `Action::primary` for emphasis. Call `Action::default_button` on
   the safe default command to expose its role. The host routes Enter after
   checking open pop-ups, text composition and validation. A destructive
   command must never be the default.
5. Apply `ViewTheme::scope` around each workspace. Read
   `workspace::colours(ui)` for custom diagrams and panels. Keep selection,
   cell focus and the context target distinct. Preserve input, scroll
   position and focus when switching between a list and its details.

## Personal themes

For external palette and language resources see [local files and corrections](files.md).
Keep the product's resolver for domain roles, inheritance and storage.

The **theme** supplies colours. The **mode** determines lightness and
contrast. A person can keep a custom theme while following the system,
or switch between packs in the same mode. Store the original accent or
stable pack ID separately from `Preference`. Translated names can change
and `Theme::id` returns `custom` for every custom accent.

| Choice | Integration |
| --- | --- |
| Shared default | Call `appearance::brand` for the complete style and use its returned palette. `Palette::brand` supplies the colours and `palette.workspace()` provides the derived layers and states. |
| Preset or personal accent | Start with `Theme::Violet`, `Sky`, `Teal`, `Orange` or `Custom(Rgb)`. Use `theme.profile(density).palette(mode)`. Retain the seed when colours adapt to contrast. |
| Custom surfaces | Start at `profile.surfaces(mode)`, set the desired backgrounds and call `Profile::palette_with_surfaces`. See the [tested example](../crates/flieder-egui/README.md#personal-themes). |
| User pack | Enable `theme-file` and call `ThemeFile::load` and `ViewTheme::from_file`. For another format, resolve inheritance and map all roles in the host before calling `Palette::validate`. Check host-specific roles and compositing separately. |
| Portable editor | Enable `theme-file`. Register typed validators in `ThemeRegistry`, parse the original bytes and retain the [complete document](portable-themes.md#application-api) when saving. Use `document.theme()` for the display snapshot. |

Store the chosen theme identity. `Theme::Violet` selects the shared default.
`Theme::Custom(Rgb::VIOLET)` and `Profile::new` select personal colours,
even with the same seed. Rebuilding a preset from its RGB value loses this
distinction. Replace former factory colours in built-in defaults only.
See [how to resolve personal palettes](design/personal-themes.md).

`Profile::resolve` selects a whole profile in personal, team, then product
order. Use the same effective density for a colour-only change. A reset
to the brand default must leave saved packs and accessibility choices intact.

Use `appearance::complete` with the resolved palette,
density and motion whenever any of them changes. For independent views
or distinct control roles use [`ViewTheme`](design/personal-themes.md).
Use `ViewTheme::from_profile` to retain scoped action and toolbar metrics.
Apply the complete style before drawing. Partial updates can leave stale
grid, table and IME colours in a new palette.

Prepare each candidate before switching. Check the final roles in every
mode the pack supports. Report contrast issues with the mode and failing
pair. Preserve the host's warning and safety rules.
If loading or activation fails, retain the last working appearance. If a
saved pack is unavailable at startup, use a compatible default and keep
the saved ID for recovery. Never persist a temporary system override.

## Languages

Use `Catalogue::try_new(tag, sources)` for a language with any number of FTL
sources. Build the whole candidate before switching. Validate protected wording,
required application keys and variables in the host. Reuse the same catalogue
for keyboard labels, visible controls and accessible names. Use
`mode_picker::show` with `|key| labels.label(key)`.
Pass `FluentArgs` to `format` or `attribute` for parameterised values.

Enable `fluent` on `flieder-egui` or use `flieder-i18n` directly.
[Fluent extensions](fluent-extensions.md) give each product or plug-in its
own versioned catalogue. Keep the application's existing `Catalogue` for
shared labels. Activate only the extension versions the host understands.

- A project may supply a shared ID once. Duplicate entries, malformed resources
  and blank or unresolvable shared labels are errors. Existing plain text can
  be supplied with `i18n::literal` without interpreting its contents as syntax.
- For [imported translations](files.md#languages-and-corrections), use
  `Catalogue::loader` and call `finish()` after the last correction.
  Handle `Error::Source` at this step too. Retain the supplied path and
  line when reporting `ExpansionLimit` or `ReferenceCycle`. Keep the active
  catalogue if the replacement fails. Use
  `Catalogue::try_new_with_options` for trusted application text with a
  fallback catalogue and optional host number formatter. Missing application
  messages and attributes follow the configured chain. A formatting error in
  a present message is reported.
- For shared labels, a provided same-language parent precedes the bundled
  language. German and English retain local defaults ahead of a different
  language. Other locales consult the configured fallback before British English.
  Shared values are cached at load time. Resource references resolve inside a
  single Fluent bundle. Never concatenate translated sentence fragments.
- Directional isolation is enabled by default. Keep an existing host's explicit
  formatting contract where required. Verify screen-reader order, script fonts,
  shaping, direction and line breaks separately with actual users and devices.

## Compatibility checks

Check the shared default and separately saved choices [during migration](design/verification.md).
Use realistic files and both German and British English. Compare keyboard,
pointer, touch and accessibility output before accepting new images.

| Consumer | Integration work | Preserve and test |
| --- | --- | --- |
| P4KX | Use the shared picker, catalogue and action measurements. Remove extra width allowances for primary edges. Check narrow tabs by role and selected state. | Personal Orange and existing profiles, archive commands, German and English, Noto Sans and stored density. |
| Spurwerk planning and construction | Align factory palettes and the UI kit. Migrate the menu, workspace and panel tabs, grouped tools, parts table and inspector. | Dimmed, custom packs, system contrast, signals, plan symbols, scale and print. |
| Spurwerk operation | Apply the same control roles to the desk, throttle and monitor. Reserve stop and power targets outside overflow. | Independent protected inputs during dialogs, device changes, status cues and the host's safety policy. Use inert commands. |
| AnotherCrewLink Desktop | Update the vendored revision and colour expectations together. Recheck lobby and settings in all four modes. | Named themes, overlay, key conflicts, prompts, device and voice rules, 37 locales and reading direction. |
| Tallyline | Integrate the common four modes, geometry and Fluent resources. Map explicit Sky colours per mode and compare host fonts with Noto Sans. | Masking, approval order, protected wording, test indicator, focus cycle and unsent drafts. |
| Spurwerk Depot | Update the embedded [web styles](../web/) and factory colour checks together. Regenerate offline pages. | System and Dimmed choices, form data, language switches, print modes and scale. |
| Flieder galleries | Check [Studio and embedded colours](design/integrations.md#reproduce-the-evidence), [control sizes](design/density.md#compare-the-native-windows) and the web gallery. | The same roles across Rust, JSON and CSS, keyboard access, forced colours and independent print output. |

When an existing product specification still prescribes another default,
record the difference and align that specification during adoption. Keep
explicit personal choices. A former factory setting alone does not establish
a personal preference. Review licences and packaging, test a live language
change during editing and repeat native checks with assistive technology
and physical devices before release.
