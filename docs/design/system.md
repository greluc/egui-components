# System appearance

The host reads the desktop, resolves any forced colours and supplies one
snapshot per window. Register a change listener and request a repaint of
the affected viewport from the listener if the actual read must happen on
the UI thread. The window can otherwise remain asleep. Refresh stale
system values on focus gain where the platform requires it.

## Interpreting a report

| Input | Host behaviour |
| --- | --- |
| No new report | Pass `None` to `Settings::update`. Keep the last snapshot. |
| `SystemMode::Unreported` | Explain that the platform has no usable signal. Choose the host fallback. |
| `SystemMode::NoPreference` | The platform explicitly permits either scheme. Resolve the person's neutral profile. |
| `SystemMode::Preferred(mode)` | Use that scheme when following the system. Keep forced colour overrides separate. |

The default fallback for greluc is Dark. Save the choice and original
pack ID. A fixed mode can still receive new text, motion and caret
settings. Never derive them from the selected colour profile.

```rust
use egui::{Context, Style, ViewportId};
use flieder_egui::design::{Mode, Preference, Theme};
use flieder_egui::system::{DisplayScale, Settings};
use flieder_egui::{Density, Motion, ViewTheme};

fn refresh(
    ctx: &Context,
    baseline: &Style,
    current: &mut Settings,
    report: Option<Settings>,
    display: &mut DisplayScale,
    preference: Preference,
    saved_zoom: f32,
) -> (Style, ViewTheme) {
    display.observe(report);
    current.update(ctx, ViewportId::ROOT, report);
    let mode = preference.resolve_report(current.mode, Mode::Dark, Mode::Dark);
    let palette = Theme::Violet.profile(Density::Comfortable).palette(mode);
    let view = current.resolve(ViewTheme::new(palette, Density::Comfortable, Motion::Standard));
    ctx.set_zoom_factor(display.zoom(saved_zoom));
    (current.style(baseline, view), view)
}
```

Install fonts and apply the host type scale to the original baseline
once. Rebuild the style from that baseline on changes. Set it before
painting the panels and use the returned view for `scope` and pop-ups.
Use `ViewTheme::update` for a changed resolved palette. Keep a distinct
viewport ID and settings snapshot for each independently themed window.

Create `DisplayScale::default()` for ordinary monitor scaling. Use
`DisplayScale::x11()` only if X11 or XWayland includes the initial text
factor in display DPI. Feed it the first available report. For example,
at an initial factor of 1.25, a saved zoom of 1.25 becomes 1.0 at the
egui boundary. If the person subsequently selects 200% text, the
correction remains 1.25. Only text grows. A monitor change still uses
the actual monitor DPI. Apply context-wide zoom once for shared windows.

## Forced colour pairs

Keep the saved `ViewTheme` and unscaled `Style` separate from the current
report. Supply the complete set of opaque sRGB colours only while the
platform is forcing its own scheme. A host reading Windows values maps
Window and WindowText to `window`, ButtonFace and ButtonText to `button`,
Highlight and HighlightText to `highlight`, and Hotlight to `hotlight`.
The same roles work on other platforms. Check each pair together.
Do not invent missing foregrounds or derive a button label from body text.
Keep the last complete report while a read is incomplete. When forced
colours are switched off, submit fresh settings without an override.

```rust
use egui::{Context, Style, ViewportId};
use flieder_egui::ViewTheme;
use flieder_egui::system::{ForcedColours, Settings};

fn apply_report(
    ctx: &Context,
    window: ViewportId,
    settings: &mut Settings,
    baseline: &Style,
    saved: ViewTheme,
    preferences: Settings,
    colours: Option<ForcedColours>,
) -> (Style, ViewTheme) {
    let report = colours.map_or(preferences, |c| preferences.with_forced_colours(c));
    settings.update(ctx, window, Some(report));
    (settings.style(baseline, saved), settings.resolve(saved))
}
```

Call `appearance::install` once per context. Apply the returned style
before the first panel, then use the resolved `ViewTheme::scope` and
`ViewTheme::popup` for the window. This carries the independent foregrounds
through controls, editable fields, selected rows, pop-ups and dialogs.
Use the resolved palette for custom painting. The window pair determines
lightness and the stronger contrast outlines. A two-tone focus ring,
selection marks and unavailable-state dashes remain separate from colour.
Repeat for each viewport. Reuse the saved theme when processing each
new report to recover the personal colours and original text scale.

## Host symbols

Keep the original artwork, both approved ink candidates and the backing
colour in the host. Check the actual surface in each state. A non-text
symbol needs at least 3:1. The resolver tries both inks on that surface
before considering the backing. If neither combination works, the host
needs another approved treatment. Validate any text independently.
Resolve these colours before drawing the control and retain a tested
fallback on failure.

```rust
use egui::{Color32, Id, Painter, Rect, Ui, Vec2};
use flieder_egui::design::SymbolInk;
use flieder_egui::{first_presses, symbol};

fn capture(
    ui: &mut Ui,
    id: Id,
    label: &str,
    ink: SymbolInk,
    draw: impl FnOnce(&Painter, Rect, Color32),
) -> Result<usize, String> {
    let target = symbol::button(ui, id, label)?;
    let artwork = Rect::from_center_size(target.rect.center(), Vec2::splat(24.0));
    symbol::paint(ui.painter(), artwork, ink, |painter, colour| {
        draw(painter, artwork, colour);
    });
    Ok(first_presses(ui, &target))
}
```

Use a visible companion label for any critical action. Keep the
[fixed command area](../../crates/flieder-egui/tests/workspace.rs)
out of scrolling work and ordinary modal content. Immediate activation
is opt-in. Handle the count once, without also dispatching a click on
release. Commands, priorities and any independent stop path stay with the
host. [System](../../crates/flieder-egui/tests/system.rs) and
[symbol tests](../../crates/flieder-egui/tests/symbol.rs) use synthetic
reports and input only.

## Large text in a narrow window

Keep the current state and its symbol together. Give each command an
identity that remains stable across translations and changes when the
meaning changes. For example, give Resume a different ID from Pause
so releasing the pointer after a pause cannot resume the operation.

Pass both the full and short translations to `banner::Caption::new`.
Use a deliberate line break in a short form where the language permits
one. The banner measures at the current scale every frame. It first
tries both full captions, then both short ones, then stacks the controls.
It exposes the full names in AccessKit in each layout. Check that the
short forms are clear and fit the intended languages. For an individual
button use `Action::accessible_name` with its full wording.

```rust
use egui::{Id, Painter, Rect, Ui};
use flieder_egui::banner::{self, Caption};
use flieder_egui::{first_presses, status};

fn controls(
    ui: &mut Ui,
    paused: bool,
    state: Caption<'_>,
    command: Caption<'_>,
    draw: impl FnOnce(&Painter, Rect),
    heading: &str,
    messages: &[&str],
) -> usize {
    let action = banner::show(ui, Id::unique(("export", paused)), state, command, draw);
    let count = if paused {
        usize::from(action.clicked())
    } else {
        first_presses(ui, &action)
    };
    status::details(ui, Id::unique("history"), heading, messages);
    count
}
```

Place the bounded history below the banner. Give it a translated name
and enough room for at least one complete line. Touch scrolling, Page Up,
Page Down, Home and End move through the messages. Every label retains
its full value. Check the [combined view](../../crates/flieder-egui/tests/banner.rs)
on the first frame after a resize and after a press. The [history checks](../../crates/flieder-egui/tests/status_details.rs)
exercise touch, keys and assistive actions at large text sizes.
