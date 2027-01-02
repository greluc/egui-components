# flieder-egui

[Flieder UI](https://github.com/greluc/flieder) provides independent desktop
controls for egui. The `fluent` feature enables the shared language runtime.
The separate `noto-sans` feature embeds the [common typeface](assets/noto-sans/README.md).

Flieder UI 0.12.0 uses lime primary actions in Dark and violet in Light.
Use `Action::default_button` for the default role, `Toolbar::commands`
for priority routing and `workspace` for responsive layouts. Start with
desktop controls and require confirmed touch for larger touch targets.
Run the `workspaces` example from the repository with the `studio`
feature on `flieder-egui-integrations`.

Use [`Field::with_error`] or an error [`Notice`] for a wrapping correction.
For a short passive status, use [`feedback::Badge`] with [`feedback::Tone::Error`].
Measure the badge in its own [`ViewTheme::scope`] after any change of
language, font or palette. Its width includes the symbol and frame.

For narrow `workspace::Details`, keep the same collection state and
stable object keys. Returning from a preview restores keyboard focus
to the collection and the position of its active row or cell.

Pass original translations to `Notice` and `Action`. The adapter orders
mixed-direction text for display after wrapping. Keep your script fonts
installed and test [reading and copying](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/egui.md#bidirectional-notices-and-actions)
with your own translations. No extra feature is required.

Use [`reading::heading`] and [`reading::label`] for standalone copy
that needs the same reading order. Both accept the host's localised text.

```rust
use flieder_egui::reading;

fn show_status(ui: &mut egui::Ui, title: &str, status: &str) {
    reading::heading(ui, title);
    reading::label(ui, status);
}
```

See the [integration guide](https://github.com/greluc/flieder/blob/v0.12.0/docs/hosting.md)
and [0.12.0 migration checks](https://github.com/greluc/flieder/blob/v0.12.0/docs/design/verification.md#flieder-ui-0120)
for application setup. This example uses the host's own fonts.

```toml
[dependencies]
egui = { version = "=0.38.1", default-features = false }
flieder-egui = { version = "=0.12.0", features = ["theme-file", "fluent", "icons", "tiles"] }
egui_tiles = { version = "=0.19.0", default-features = false }
```

The `theme-file` feature enables validated colour packs with `ThemeFile::load`
and [portable documents](#portable-theme-documents) with `ThemeDocument`.
With `fluent`, use `Catalogue::loader` and its
`file` and `correction` methods to build a replacement snapshot. Add
`CatalogueExtensions` for independent, versioned plug-in translations. The
`icons` feature provides named Tabler button and painting APIs. Distribute
the [Tabler notice](assets/tabler/LICENSE) with those assets.

For free panel layouts, use `workspace::dock_area` after
reserving any protected commands with `protected_surface::docked_pair`.
Use `workspace::panel_viewport` inside a short pane for local vertical
scrolling of its tabs, menu and content. Choose `tiles::resizable`
for tree-managed pointer resizing or
`tiles::hosted` for host-managed dividers. Use `workspace::body` for
a bounded page. Measure its heading with `workspace::measure_headline`.
For platform contrast, pass complete pairs to
`system::Settings::with_forced_colours` and retain the saved theme.

Use `workspace::NavigationHeader` to fit a product
name, optional host texture, workspace tabs, status and ordinary commands.
Measure commands with their current labels and include the gaps. Keep
the product name readable when the mark cannot fit. Set `.mark_gap(8.0)`
for a fixed eight-point gap between a visible mark and the name.

Use `workspace::Details::set_inspector_placement` with
`workspace::InspectorPlacement::Top` to bring the return command to the
top when opening narrow details. The default `Reveal` only scrolls when
the command needs to come into view.

Use `Item::tab(key, label)` for a text tab or add a distinct outline with
`.icon(Icon::Browse)` when the `icons` feature is enabled. Recheck
`Bar::tabs_width` after changing the artwork or language. Keep the same tab keys across layout changes.

Enable `dock` for `dock::show_fixed` with `egui_dock` 0.23.0. The host
owns the arrangement and supplies localised titles and panel content.

No optional feature is needed for `navigation::Bar::responsive_menu_bar`,
`collections::Collection::show_external` or `protected_surface::pair`.
Use `density_picker::preview` for an inert gallery sample with independent
selection and feedback. Keep `density_picker::show` for actual input.

## Shared type

When the application already supplies the faces, use `typography::install_host`.
Otherwise enable `noto-sans` and install the fonts before the first frame.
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

## greluc default

Install the provider once and apply the resolved mode and input policy
before creating panels. The host tracks input capabilities, the draft and
whether the preview is open. Supply the actual translated strings.

```rust
use egui::{Id, TextEdit, Ui};
use flieder_egui::design::{Capabilities, Density, DensityPreference, Mode};
use flieder_egui::{Action, Field, Motion, appearance, dialog};

fn editor(ui: &mut Ui, title: &mut String, open: &mut bool, mode: Mode, input: Capabilities) {
    let density = DensityPreference::Automatic.resolve(input, Density::Comfortable);
    let palette = appearance::brand(ui.style_mut(), mode, density, Motion::Reduced);
    let id = Id::unique("review");
    let error = title.trim().is_empty().then_some("Enter a title.");
    let control = TextEdit::singleline(title).desired_width(f32::INFINITY);
    ui.add(Field::new(id.with("title"), "Title", control).with_error(error));
    let preview = Action::primary(id.with("preview"), "Preview", &palette);
    let button = ui.add_enabled(error.is_none(), preview);
    *open = dialog::preview(ui, &button, *open || button.clicked(), "Draft", "Close", |ui| {
        ui.label(title.as_str());
    });
}
```

See the workspace Studio for a complete application. For multiple panes,
call `responsive::panes` with the minimum translated pane width and stable
IDs. Use `status::show` for static activity and `progress::show` when the
total is known.

## Tiled panels

In 0.4.0 the `tiles` and `dock` features are independent.
Enable `tiles` and add `egui_tiles` 0.19.0 to the application. Keep the
tree and its stable identity in the host. Use `tiles::behaviour` for
Studio's fixed panes or `tiles::hosted` for your own headers and splitters.

Pass the measured minimum pane size and gap in logical points. The
preview stroke marks a possible drop target. The render callback returns
the pane's `UiResponse`. This example draws a localised heading.

```rust
# #[cfg(feature = "tiles")] {
use egui::Ui;
use egui_tiles::{Tree, UiResponse};
use flieder_egui::tiles;

fn panels(ui: &mut Ui, tree: &mut Tree<String>, minimum: f32) {
    let layout = tiles::PanelLayout {
        minimum,
        gap: ui.spacing().item_spacing.x,
        preview: ui.visuals().widgets.active.bg_stroke,
    };
    let mut panes = tiles::hosted::<String>(
        layout,
        |title| title.into(),
        |ui, _, title| {
            ui.heading(title.as_str());
            UiResponse::None
        },
    );
    tree.ui(&mut panes, ui);
}
# }
```

## Personal themes

Applications can offer personal themes alongside the brand default. Use
`mode_picker::show` for System or a fixed mode and `theme_picker::show` for
four presets and one optional custom accent. Keep a named pack's ID and
original values in the host. Several packs can share the same accent.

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

Keep the original seed when switching modes. For example, a person can
choose an accent and change the dark canvas without changing the other
three backgrounds.

```rust
use flieder_egui::design::{ContrastError, Density, Mode, Rgb, Theme};

let seed = Rgb::new(0x00, 0x71, 0x65);
let profile = Theme::Custom(seed).profile(Density::Comfortable);
for mode in Mode::ALL {
    let mut surfaces = profile.surfaces(mode);
    if mode == Mode::Dark {
        surfaces.canvas = Rgb::new(0x12, 0x20, 0x2d);
    }
    let palette = profile.palette_with_surfaces(mode, surfaces)?;
    assert_eq!(palette.canvas, surfaces.canvas, "chosen canvas in {mode:?}");
}
# Ok::<(), ContrastError>(())
```

### Portable theme documents

Enable `theme-file` and parse the bytes with `ThemeDocument::parse` before
drawing. For product rules, register your validators with `ThemeRegistry`
and use its `parse` method. Keep the whole document so other applications'
data survives edits. Start the editor with
`Draft::new(Theme::Custom(document.theme().accent()))`.

Collect the command from `theme_editor::show` during drawing. After the
frame, apply it to the document and update the chosen view. Cancel keeps
the saved profile. A rejected edit restores the last valid seed.

```rust
# #[cfg(feature = "theme-file")] {
use egui::{Context, ViewportId};
use flieder_egui::design::{Theme, ThemeDocument, ThemeDocumentError};
use flieder_egui::theme_editor::{Draft, Edit};
use flieder_egui::ViewTheme;

fn confirm(
    command: Option<Edit>,
    draft: &mut Draft,
    document: &mut ThemeDocument,
    view: &mut ViewTheme,
    context: &Context,
    viewport: ViewportId,
) -> Result<(), ThemeDocumentError> {
    if !matches!(command, Some(Edit::Apply | Edit::Reset)) {
        return Ok(());
    }
    if let Err(error) = document.set_accent(draft.saved().accent()) {
        *draft = Draft::new(Theme::Custom(document.theme().accent()));
        return Err(error);
    }
    let next = ViewTheme::from_file(document.theme(), view.palette.mode, view.density, view.motion);
    view.update(context, viewport, next);
    Ok(())
}
# }
```

For file-backed settings, prepare a separate candidate from the saved bytes.
Serialise it with `to_toml` and complete the host's save before replacing
the live document or updating views. On failure report the error and keep
the last working document, file and views. Give each view a stable ID of
its own even when several views select the same profile.

### Independent views

Use `appearance::complete` for a single resolved palette. For named packs,
pass stable host keys to `theme_picker::show_packs`. To edit an accent,
keep a `theme_editor::Draft` across frames. Draw each view and detached
pop-up with its own validated colours. Keep the view and control IDs
stable when the theme changes.

```rust
use egui::{Id, Popup, Ui};
use flieder_egui::design::{ContrastError, ControlColours, Palette};
use flieder_egui::{Action, Density, Motion, ViewTheme};

fn resolve(palette: Palette, controls: ControlColours, density: Density, motion: Motion)
    -> Result<ViewTheme, ContrastError>
{
    controls.validate(&palette)?;
    Ok(ViewTheme::new(palette, density, motion).with_controls(controls))
}

fn tools(ui: &mut Ui, id: Id, theme: &ViewTheme, label: &str, detail: &str) {
    theme.scope(ui, id, |ui| {
        let open = ui.add(Action::new(id.with("details"), label));
        theme.popup(Popup::menu(&open), |ui| ui.label(detail));
    });
}
```

Resolve each candidate once when its inputs change. Use `theme.apply`
before constructing the window panels and `theme.scope` for pack-specific
controls. `selection::row` applies the item colours and marker to row content.
The host supplies the selection semantics and handles commands.

## Lower-level style application

Install the text edit provider once per context, then apply the palette to each style.
This replaces egui’s text edit provider. A custom field frame owns its focus outline.
Use `appearance::apply` and `appearance::layout` to preserve host settings
such as table edges and IME underlines. Use `appearance::complete` for a
full palette change, including when switching away from the brand default.

```rust
use egui::{Context, Id, Ui};
use flieder_egui::design::{Mode, Preference, Profile};
use flieder_egui::{Motion, Notice, Severity, appearance, mode_picker};

fn setup(context: &Context) {
    appearance::install(context);
}

fn settings(
    ui: &mut Ui,
    profile: &Profile,
    choice: &mut Preference,
    system: Option<Mode>,
    tag: &str,
) {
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

## Host-managed forms and passive values

Use a distinct ID for each example. Draw the fields before checking the
window's default action. Keep the saved value separate from the draft.

```rust
use egui::{Id, Key, Ui};
use flieder_egui::inputs::{CapturedKey, Choice, Choices, Edit, EscapeKey, ShortcutEvent, ShortcutField};

fn source(ui: &mut Ui, current: Option<u8>, refresh: &mut bool) -> Option<u8> {
    let items = [Choice::new(1, "Local"), Choice::new(2, "Shared")];
    let list = Choices::new(Id::unique("source"), "Source", &items)
        .side_label()
        .combo_response(ui, current, "—");
    *refresh |= list.opened;
    list.confirmed
}

fn binding(ui: &mut Ui) -> Option<ShortcutEvent<CapturedKey, Key>> {
    ShortcutField::new(Id::unique("binding"), "Key", "Press and release")
        .side_label()
        .show_on_release(ui, "F8", EscapeKey::Capture, |key| {
            if key.logical == Key::F1 { Err(key.logical) } else { Ok(key) }
        })
}

fn alternative(ui: &mut Ui, current: u8) -> Option<u8> {
    let keys = [Choice::new(0, "None"), Choice::new(1, "Extra key")];
    Choices::new(Id::unique("alternative"), "Other keys", &keys).combo(ui, current)
}

fn submit(ui: &mut Ui, draft: &mut String, saved: &str) -> bool {
    let result = Edit::new(Id::unique("title"), "Title").show_response(ui, draft, saved);
    result.submitted && !draft.trim().is_empty()
}
```

The host decides whether to apply a confirmed key, validates a submitted
draft and supplies alternatives for keys the window cannot distinguish.
Use `EscapeKey::Cancel` to discard a recording with Escape. Check
`EditResponse::event` for validation or cancellation independently.

```rust
use egui::{Id, Ui};
use flieder_egui::inputs::{self, InvalidScale, Scale, Setting, Slider};
use flieder_egui::segmented::PreviewState;
use flieder_egui::{Action, ViewTheme, progress, status};

fn row(ui: &mut Ui, active: bool) -> Result<(), InvalidScale> {
    let scale = Scale::try_new(0.0..=100.0, 1.0)?;
    let slider = Slider::new(Id::unique("level"), "Level", scale)
        .accessible_name("Level · First row");
    let _change = slider.show(ui, 40.0, |step| format!("{step}%"));
    status::show_named(ui, Id::unique("state"), "Ready", "Ready · First row");
    ui.add(Action::toggle(Id::unique("mode"), "Automatic", active).polite());
    status::activity(ui, Id::unique("active"), active, "Active · First row");
    progress::meter(ui, Id::unique("reading"), "Level", Some(0.25), "25%");
    Ok(())
}

fn gallery(ui: &mut Ui) {
    inputs::preview(ui, PreviewState::Hovered, |ui| {
        let _sample = Setting::new(Id::unique("sample"), "Show grid").switch(ui, true);
    });
    let field = Setting::new(Id::unique("live"), "Show grid").switch_response(ui, true);
    if field.response.has_focus() {
        ui.scroll_to_rect(ViewTheme::focus_rect(&field.response), None);
    }
}
```

A field with a separate unit keeps the editable draft free of the suffix.
For a transient action, retain the previous focus ID while the form is open.

```rust
use egui::{Id, Ui};
use flieder_egui::dialog::{self, Choice, FormAnchor, Outcome};
use flieder_egui::inputs::Number;
use flieder_egui::progress;

fn properties(ui: &Ui, previous: Id, open: bool, draft: &mut String) -> Outcome<u8> {
    let anchor = FormAnchor::new(Id::unique("properties"), previous);
    dialog::form_at(ui, anchor, open, "Properties", &[Choice::cancel(1, "Close")], |ui| {
        let field = Number::unbounded(Id::unique("length"), "Length").unit("mm");
        let _event = field.show(ui, draft, 5.0, |text| text.parse().ok(), |n| n.to_string());
        progress::show_task(ui, 0.57, "Printing", "57 %");
        true
    })
}
```

Choose [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) for the code.
The optional fonts retain their [Open Font License](assets/noto-sans/OFL.txt).

## Desktop composition

Use translated labels and stable IDs for each target. Measure a group in the
current style before passing it to [`responsive::Toolbar`]. Keep the host's
confirmed value separate from a drag preview. [`inputs::Number`] accepts
typed values and [`inputs::Slider::show_phased`] provides a separate drag
target with cancellation and keyboard access.

Use [`progress::Count`] to derive the visible whole percentage and the fill
from the same source. The application supplies the translated text and
decides when a task can be cancelled.

```rust
use egui::{Id, Ui};
use flieder_egui::progress::{self, Count, Task};

fn report(ui: &mut Ui, id: Id, name: &str, done: u64, total: u64,
          waiting: &str, format: impl FnOnce(u8) -> String) {
    if let Some(count) = Count::new(done, total) {
        let text = format(count.percent());
        progress::task(ui, id, name, Task::Running(count, &text));
    } else {
        progress::task(ui, id, name, Task::Waiting(waiting));
    }
}
```

For large sources use [`collections::State::set_indexed`] with matching
lookups on one immutable snapshot. Supply only loaded branches with
[`collections::State::set_loaded_tree`]. For variable heights pass measured
offsets to [`reading::Report`]. A [`reading::LayoutKey`] describes the display
conditions. Include the data revision and font changes in the host cache.
