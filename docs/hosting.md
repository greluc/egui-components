# Host integration

Prepare the selected theme and locale on a preference change. Draw using
the immutable result. The application owns the brand default, settings
store and system signals. [Personal themes](adr/0006-personal-themes.md)
are supported in egui applications, including greluc products.

The [0.6.0 dependency pins](../README.md#flieder-ui) target egui 0.38.1.
Check the registry packages in an isolated consumer before changing the
application's dependency pins.

## Typography

Use Noto Sans Regular and SemiBold in every desktop profile. If the host
already supplies the faces, use `typography::install_host` with their
registered names. Otherwise enable `noto-sans` and call `typography::install`.
Call `typography::apply` on each baseline style. Keep script fallbacks
and fixed-width data faces. Change the palette independently of typography.
Include the font licence in the distributed application.

## Colour and geometry

Install `appearance::install(&context)` once per egui context alongside the
font setup. Start with `Preference::System` unless a choice is stored.
Call `preference.resolve(system, Mode::Dark)` whenever the system changes.
Keep the preference separate from the resolved result. Forced platform
colours take precedence. Use `Preference::resolve_report` for distinct
unreported and neutral schemes. Apply [system reports](design/system.md)
independently of the chosen colours. Resolve [control size](design/density.md)
with `DensityPreference::resolve` and simultaneous capabilities. See
[input changes across windows](design/input-switching.md) for a stricter
host policy on hybrid devices. Use `density_picker::preview` for independent
gallery states and `density_picker::show` for the live preference.
Before creating panels, apply the chosen style to each affected view.
Repeat on palette, mode, density or motion changes, including live reloads.
Pass the same palette to primary actions, notices and custom painting.
Read the [selection and focus contract](components.md#selection-and-progress)
before providing a custom text edit frame.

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
| greluc default | Call `appearance::brand` for the complete violet and lime style and use its returned palette. `Palette::brand` supplies the colours alone. |
| Preset or personal accent | Start with `Theme::Violet`, `Sky`, `Teal`, `Orange` or `Custom(Rgb)`. Use `theme.profile(density).palette(mode)`. Retain the seed when colours adapt to contrast. |
| Custom surfaces | Start at `profile.surfaces(mode)`, set the desired backgrounds and call `Profile::palette_with_surfaces`. See the [tested example](../crates/flieder-egui/README.md#personal-themes). |
| User pack | Enable `theme-file` and call `ThemeFile::load` and `ViewTheme::from_file`. For another format, resolve inheritance and map all roles in the host before calling `Palette::validate`. Check host-specific roles and compositing separately. |
| Portable editor in 0.4.0 | Enable `theme-file`. Register typed validators in `ThemeRegistry`, parse the original bytes and retain the [complete document](portable-themes.md#application-api) when saving. Use `document.theme()` for the display snapshot. |

Store the chosen theme identity. `Theme::Violet` selects the greluc default.
`Theme::Custom(Rgb::VIOLET)` and `Profile::new` select personal colours,
even with the same seed. Rebuilding a preset from its RGB value loses this
distinction. See [decision 0009](adr/0009-lime.md).

`Profile::resolve` selects a whole profile in personal, team, then product
order. Use the same effective density for a colour-only change. A reset
to the brand default must leave saved packs and accessibility choices intact.

Use `appearance::complete` with the resolved palette,
density and motion whenever any of them changes. For independent views
or distinct control roles use [`ViewTheme`](design/personal-themes.md).
The lower-level `appearance::apply` and `appearance::layout` preserve some
host settings. In 0.2.0, layering them over `appearance::brand` can leave
old grid, table and IME colours. Keep the affected host adapter until
a release with the complete API passes the consumer checks.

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

Enable `fluent` on `flieder-egui` or use `flieder-i18n` directly. In 0.4.0,
[Fluent extensions](fluent-extensions.md) give each product or plug-in its
own versioned catalogue. Keep the application's existing `Catalogue` for
shared labels. Activate only the extension versions the host understands.

- A project may supply a shared ID once. Duplicate entries, malformed resources
  and blank or unresolvable shared labels are errors. Existing plain text can
  be supplied with `i18n::literal` without interpreting its contents as syntax.
- Use `Catalogue::try_new_with_options` for a fallback catalogue and optional
  host number formatter. Missing application messages and attributes follow
  the configured chain. A formatting error in a present message is reported.
- For shared labels, a provided same-language parent precedes the bundled
  language. German and English retain local defaults ahead of a different
  language. Other locales consult the configured fallback before British English.
  Shared values are cached at load time. Resource references resolve inside a
  single Fluent bundle. Never concatenate translated sentence fragments.
- Directional isolation is enabled by default. Keep an existing host's explicit
  formatting contract where required. Verify screen-reader order, script fonts,
  shaping, direction and line breaks separately with actual users and devices.

## Compatibility checks

The following inputs describe existing fixtures. Compare the brand default
and explicit personal choices [during migration](design/verification.md).
Distinguish a saved choice from an old product default.

| Host | Load through this library | Compare against existing behaviour |
| --- | --- | --- |
| P4KX | Shared picker and catalogue, German and English FTL | Orange, Noto Sans, window chrome, archive commands and density |
| Spurwerk | Resolved pack roles, formatter and language chain | Dimmed and system contrast, canvas colours, signals and safety inputs |
| Tallyline | Sky, Violet and embedded Fluent resources | Slate surfaces, approved wording, verification order and test indicator |
| AnotherCrewLink | Named themes, shared Fluent labels from existing translations | Desktop keys, prompts, device and voice rules, overlay and reading direction |

The comparison and probes do not remove release, dependency or native acceptance
requirements. Test both initial load and a live language change with input in progress.
