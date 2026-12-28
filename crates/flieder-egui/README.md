# flieder-egui

[Flieder UI](https://github.com/greluc/flieder) provides independent desktop
controls for egui. The `fluent` feature enables the shared language runtime.
The separate `noto-sans` feature embeds the [common typeface](assets/noto-sans/README.md).

## Shared type

Enable `noto-sans` and install the fonts before the first frame.
Apply the type scale to each style. Keep fixed-width families for data.
For custom text use the proportional family or the named `typography::SEMIBOLD`
family. Include `typography::LICENCE` with the fonts in your application.

```rust
# #[cfg(feature = "noto-sans")] {
use egui::{Context, FontDefinitions};
use flieder_egui::typography;

let context = Context::default();
let mut fonts = FontDefinitions::default();
typography::install(&mut fonts);
context.set_fonts(fonts);
context.all_styles_mut(typography::apply);
# }
```

## Themes and Fluent

```rust
# #[cfg(feature = "fluent")] {
use flieder_egui::design::{Density, Message, Mode, Theme};
use flieder_egui::i18n::Catalogue;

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

Install the text edit provider once per context, then apply the palette to each style.
This replaces egui’s text edit provider. A custom field frame owns its focus outline.

```rust
use egui::{Context, Id, Ui};
use flieder_egui::design::{Mode, Preference, Profile};
use flieder_egui::{Motion, Notice, Severity, appearance, mode_picker};

fn setup(context: &Context) {
    appearance::install(context);
}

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

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for the code.
The optional fonts retain their [Open Font License](assets/noto-sans/OFL.txt).
