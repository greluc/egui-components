# egui-components

Shared desktop controls, appearance and accessibility for egui 0.38.1.
The [design system](docs/design/README.md) defines four modes, a deep violet
profile, team defaults and the boundary between the library and each host.

| Package | Minimum Rust | Responsibility |
| --- | --- | --- |
| [egui-design](crates/design/) | 1.99.0 | Dependency-free colour roles, contrast, mode resolution, profiles and typed language keys |
| [egui-i18n](crates/i18n/) | 1.99.0 | Thread-safe Fluent bundles, fallbacks, attributes and validated labels |
| [egui-components](src/) | 1.100.0 | egui styles, keyboard actions, theme and mode pickers, accessible notices and optional Noto Sans |

## Themes and Fluent

Desktop applications use the `fluent` feature to share the catalogue runtime.
Use `noto-sans` independently to embed the common typeface. A translation tool
can use `egui-i18n` without linking egui. See the [integration guide](docs/hosting.md)
for product overrides and the [design contract](docs/design/README.md) for contrast.

```rust
# #[cfg(feature = "fluent")] {
use egui_components::design::{Density, Message, Mode, Theme};
use egui_components::i18n::Catalogue;

let labels = Catalogue::try_new("de-DE", ["egui-sky = Himmelblau"])?;
let profile = Theme::Sky.profile(Density::Comfortable);
let palette = profile.palette(Mode::LightContrast);
assert_eq!(labels.label(Message::Apply), "Übernehmen");
assert_eq!(labels.label(Theme::Sky.label()), "Himmelblau");
assert!(palette.validate().is_ok());
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Start here

```rust
use egui::{Id, Ui};
use egui_components::design::{Mode, Preference, Profile};
use egui_components::{Motion, Notice, Severity, appearance, mode_picker};

fn settings(ui: &mut Ui, choice: &mut Preference, system: Option<Mode>, tag: &str) {
    let profile = Profile::default();
    let palette = profile.palette(choice.resolve(system, Mode::Dark));
    appearance::apply(ui.style_mut(), &palette);
    appearance::layout(ui.style_mut(), profile.density, Motion::Reduced);
    let picker = ui.make_persistent_id("appearance");
    mode_picker::show(ui, picker, choice, |key| key.resolve(tag, None));
}

fn warning(ui: &mut Ui, id: Id, message: &str, profile: &Profile, mode: Mode) {
    let severity = Severity::Warning;
    let style = appearance::notice(&profile.palette(mode), severity);
    ui.add(Notice::new(message, severity, style).with_id(id));
}
```

Compute the palette when preferences change. The example uses a local style.
Set the window style before creating a panel to include its background.
Use the host's catalogue and provide a unique ID for every live condition.
The existing `Notice::new` and `NoticeStyle` APIs remain available.

See the [component contract](docs/components.md), [decisions](docs/adr/README.md),
[development checks](docs/development.md), [contribution guide](CONTRIBUTING.md),
[changes](CHANGELOG.md) and [release process](docs/release.md).
Report problems using the [security policy](SECURITY.md) or public issue forms as appropriate.

## Licence

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for the code.
The optional [Noto Sans assets](assets/noto-sans/README.md) retain their own
[Open Font License](assets/noto-sans/OFL.txt).
