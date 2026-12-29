# Host integration

Prepare the selected theme and locale on a preference change. Draw using
the immutable result. Keep the system signal, settings store and team identity
in the host. greluc uses one violet identity in every product.
Contrast choice, language, density and reduced motion remain personal.

## Typography

Use Noto Sans Regular and SemiBold in every desktop profile. Enable
`noto-sans` on the egui adapter. Call `typography::install` on the host's
font definitions and `typography::apply` on each style. Keep script fallbacks
and fixed-width data faces. Change the palette independently of typography.
Include the font licence in the distributed application.

## Colour and geometry

Install `appearance::install(&context)` once per egui context alongside the
font setup. Start with `Preference::System` unless a choice is stored.
Call `preference.resolve(system, Mode::Dark)` whenever the system changes.
Keep the preference separate from the resolved result. Apply forced platform
colours and use `Density::for_input` for all available inputs. Call
`appearance::brand` on the active styles before creating panels and whenever
mode, density or motion changes. A system palette takes precedence. Use
`Palette::brand` for host drawing and keep only the appearance picker.
Read the [selection and focus contract](components.md#selection-and-progress)
before providing a custom text edit frame.

### External hosts and migration tools

The profile APIs remain available for saved settings and external users.
Use `appearance::apply` and `appearance::layout` for this path.
Use `Theme::Violet`, `Sky`, `Teal`, `Orange` or `Custom(Rgb)`. Use a stable product
identifier for each named custom theme. A translated name or the word `custom`
alone cannot distinguish two team colours. Pass the theme's profile to
`Profile::resolve` and keep `Preference` separate.

The default Sky accent shares the library's neutral surfaces. For product-specific
surfaces start at `Surfaces::for_mode`, override only the intended slots and call
`Profile::palette_with_surfaces` before applying the style. For a fully specified
pack, validate its resolved `Palette` after assigning the roles. Report the failing
pair to the settings view and retain the current palette on failure. Independently
check native colour overrides, compositing and states drawn by the product.

## Languages

Use `Catalogue::try_new(tag, sources)` for a language with any number of FTL
sources. Build the whole candidate before switching. Validate protected wording,
required application keys and variables in the host. Reuse the same catalogue
for keyboard labels, visible controls and accessible names. Use
`mode_picker::show` with `|key| labels.label(key)`.
Pass `FluentArgs` to `format` or `attribute` for parameterised values.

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

The following inputs describe existing fixtures. Use [the migration plan](design/verification.md)
for the violet target. Never restore an old accent as a greluc override.

| Host | Load through this library | Compare against existing behaviour |
| --- | --- | --- |
| P4KX | Shared picker and catalogue, German and English FTL | Orange, Noto Sans, window chrome, archive commands and density |
| Spurwerk | User packs, formatter and language chain through the runtime | Dimmed and system contrast, canvas colours, signals and safety inputs |
| Tallyline | Sky, Violet and embedded Fluent resources | Slate surfaces, approved wording, verification order and test indicator |
| AnotherCrewLink | Named themes, shared Fluent labels from existing translations | Desktop keys, prompts, device and voice rules, overlay and reading direction |

The comparison and probes do not remove release, dependency or native acceptance
requirements. Test both initial load and a live language change with input in progress.
