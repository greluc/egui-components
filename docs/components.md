# Component contract

## Shared application layout

Follow [Design D](design/workspaces.md) in all application shells.
Use [`workspace::NavigationHeader`](design/workspaces.md#combine-a-mark-navigation-and-commands)
for a host mark, name, measured tabs, status and ordinary commands.
Set `mark_gap` to fix the space between the visible mark and name
independently of control density.
Use `workspace::body` and `headline` for bounded content and a responsive
command group. Give each `workspace::card` a stable host ID, accessible name
and readable painted label. Use `Details::select` to open an inspector in
a narrow pane. For previews beneath filters, choose the [initial inspector
position](design/workspaces.md#open-details-below-a-filter) on the same
`Details` instance. Give secondary actions their own hit targets and stable IDs.
Reserve protected commands before fitting any ordinary navigation.
Give a movable panel tree the remaining window with
[`workspace::dock_area`](design/workspaces.md#give-a-dock-the-full-window).
Keep the titles, end menu and content of a short pane together inside
[`workspace::panel_viewport`](design/workspaces.md#fit-a-short-pane).
Use [`measure_headline`](design/workspaces.md#budget-space-for-a-list)
before allocating a fixed page's list and preview.
Resolve [control size](design/density.md) from the saved choice and
confirmed input before measuring any controls. Use the desktop default
for missing or unreliable input reports, including a stored Touch choice.

## API and theme

A widget borrows its content for a frame. Callers own state and reconcile
events after drawing. Use the same egui version in the application and library.
Enable native AccessKit in the window host and configure fonts there.

The host maps semantic states to tokens, including high contrast palettes,
spacing, corners, density and text styles. Base dimensions on logical points
and available space. Honour reduced motion. Give each interactive control an
accessible name, keyboard operation, visible focus and a stable identity
independent of translation, order and label changes.

## Integration examples

- [System colour pairs](design/system.md#forced-colour-pairs) and [passive colour samples](design/colour-swatch.md)
- [Workspace hierarchy, protected header, commands and inspector](design/workspaces.md)
- [Action rows, passive samples, low dialogs and drawing surfaces](action-layout.md)
- [Field alignment, focus, input limits and unbounded numbers](fields.md)
- [Horizontal reading and suggestion editors](reading-editors.md)
- [Touch targets, slider steps and playback](tracks.md)
- [Table widths and selection descriptions](design/collections.md#divide-the-width-and-describe-selection)

## Control size

Resolve the [saved preference](design/density.md) with simultaneous
capabilities. Keep the choice in the application. Measure the actual
control font and hit rectangle with `ControlLayout`. Use `density_picker`
for size, `segmented::show` for one-of-many filters, `Action::toolbar`
for short actions and `Field::search` for labelled searches. Centre the
complete caption including any count. The visible surface can be smaller
than the hit area. Keep adjacent targets disjoint and include all row
actions in the measured row height. Apply [system reports](design/system.md)
on any change to the host's accessibility settings.

Use the [gallery previews](design/density.md#gallery-previews) to show a
specific option at rest, hovered, pressed, focused or disabled. Keep a
separate practice value for an interactive example. For detached windows
see [input changes between frames](design/input-switching.md).

## Notice

See [settings and feedback](design/settings-and-feedback.md) for checkbox
hints, switches, timed updates and notices with several answers.

Set `Notice::with_id` with a stable, viewport-unique ID per condition. The message
wraps to the available width. The returned response covers the frame. The
child carries the full message and the live announcement.

| Severity | AccessKit role | Priority |
| --- | --- | --- |
| Warning | Status | Polite |
| Error | Alert | Assertive |

Keep concurrent conditions visible. Use meaningful wording even without
colour. Supply the translated text and matching surface tokens together.
Supply notices and action captions in logical reading order. Keep the
[host's script fonts and directional isolates](design/egui.md#bidirectional-notices-and-actions).
Use separate host tests for glyph coverage, reading order, contrast, native
screen readers and persistence of a condition after another one clears.

## Actions and settings

Use `Action::new` for commands, `Action::primary` for the main action and
`Action::toggle` for present state. Build the ID from the viewport, item identity and
command. Labels, row indices and translated strings are unsuitable identifiers.
The host evaluates `clicked()` and updates its model once. The control forwards
disabled state, wraps text and preserves toggle semantics in AccessKit. The selected
mark is an underline. Keyboard focus surrounds the control with a separate ring.
Allow three clear points around each focusable control, including at scroll edges.

Use `Action::destructive` with an explicit verb. `Action::command` binds
a keyboard chord and its localised description. Use [navigation](design/navigation.md)
for bars, tabs, document close commands, shortcuts and nested menus.
For small windows use [responsive menu titles](design/navigation.md#leave-a-complete-work-target-visible)
and reserve the [host-controlled surface](design/protected-surface.md)
before sizing the task area. Route F6 to
[panel tabs](design/navigation.md#host-rendered-panel-tabs) from the window.
Enable `icons` for [Tabler outlines](../icons/README.md). Provide a localised
name for every icon button. The host retains its own protected symbols.
Use [a tinted raster mask](design/rotated-icons.md) for a rotated outline.

Use `Action::on_press` or `first_presses` on a custom response only for an
explicitly immediate action. Handle its count once and skip click dispatch.
Keep independently prioritised host actions separate from widget events.
Use [the narrow banner](design/system.md#large-text-in-a-narrow-window) with
translated short forms, a full name for each command and a separately
scrollable message history. Keep a distinct ID for each replacement command.

`mode_picker::show` borrows a preference and a label function. Resolve the new mode
before the next frame and reapply the style. Keep native events and settings writes
out of the callback. Follow the [shared design contract](design/README.md) for sizing,
font fallback, platform preferences and host boundaries.

Use `theme_picker::show` for [personal accents](hosting.md#personal-themes)
independently of the mode picker. Give the two pickers distinct stable IDs.
Pass the original custom colour and localised labels from the shared catalogue.
The picker offers four presets and one optional custom colour. The active
custom colour takes precedence over a different or absent suggestion.
For multiple packs, pass stable keys and localised names to
`theme_picker::show_packs`. Keep the chosen key across language changes.
For labelled hex entry, keep a `theme_editor::Draft` across frames and call
`theme_editor::show`. Preview its candidate and persist the saved choice
only on Apply or Reset. See [personal themes](design/personal-themes.md).

## Responsive forms and previews

Use `appearance::brand` for the complete greluc default or
`appearance::complete` for a resolved palette. Both set flat windows,
table and code edges, IME underlines and full disabled text opacity. Disabled
Flieder actions carry a dashed mark. Give disabled native controls an explicit
visible explanation as well as a disabled role. The lower-level calls below
let applications preserve their custom geometry.

Use `responsive::panes` with stable, distinct viewport-wide IDs, padding and
a measured content minimum. The callback draws one pane at a time in input
order. Stack below 840 points. Keep a focused field's ID independent of its
row and translation. Test the host's reading order in both directions.

Use `responsive::tasks` for one selected task when a full arrangement
does not fit. Reserve essential actions with `responsive::workspace` and
supply their measured height. Passive lines are sized to text. The work
area scrolls independently. Keep the fixed area clear of unrelated actions
and ensure at least one usable task target fits after the readouts.

Use [input controls](design/inputs.md) for composition, read-only selection,
mixed state, radio and combo choices, numeric entry and sliders.
For a movable marker or a slider with a separate final decision see
[position previews and reversible sliders](design/inputs.md#position-previews-and-reversible-sliders).
See [long values and keyboard search](design/choice-popup.md) for combo boxes.
Use [editable forms](design/form-dialog.md) for a draft with a separate
action area. See [shortcut settings](design/shortcut-settings.md) for
adaptive pages, live filtering and validated keyboard shortcuts.

Give `Field::new` an ID, a visible label and one native editor. Call
`with_error` with an actionable localised correction only while invalid.
The editor must return the response of the focusable control itself.
The wrapper links the label and sets invalidity and the description in
AccessKit. Keep the host draft intact. Provide a visible error summary and
move focus deliberately on an unsuccessful submission.

`dialog::preview` is a read-only modal. Pass the invoking response, host open
flag and translated title and close command every frame. Store the returned
flag, including after dismissal, and keep drawing the opener to restore focus.
Use wrapping content and avoid nested modals. Test small windows with a long
close label. The [adapter example](../crates/flieder-egui/README.md) also
shows a disabled preview command.
With the close action focused, use Home, End, Page Up and Page Down to
read the preview. In short windows the close action can sit beside the
text or scroll with it if its translated name needs multiple lines.

For a decision, give `dialog::decide` a stable opener and a slice of
`Choice` values including a cancellation path. Enter activates the focused
button. A destructive choice suppresses the initial primary selection.
Escape dismisses the modal. Process `Outcome::Chosen` once and keep
calling when closed so focus returns to the opener.

For [neutral high contrast](design/personal-themes.md#neutral-status-colours),
use a wrapping `Field` correction, an error `Notice` or a `feedback::Strip`
problem for explanatory text. A failed `feedback::Surface` keeps its own
symbol when supplied. For a short status, measure and draw the passive
badge in the same view. Supply the translated label.

```rust
use flieder_egui::feedback::{Badge, Tone};

fn failure(ui: &mut egui::Ui, label: &str) {
    let badge = Badge::new(label, Tone::Error);
    let width = badge.width(ui);
    badge.show(ui, width);
}
```

For an unknown duration, call `status::show` with a stable task identity and
a complete localised sentence or `Message::Busy`. It sets polite status
semantics without continuous repaint. Coalesce frequent updates. Use
`status::line` for a passive readout. Push distinct events into a
host-owned `status::Queue` and call `show` in a stable visible region.
Only one new event reaches the live node per frame.

## Selection and progress

Use [collections](design/collections.md) for virtual tables, lists and trees.
Keep the projection, selection, sort and expansion state alongside the data.
Use [host-controlled selection](design/collection-selection.md) when
multiple views share selected objects or require a row context menu.
Supply stable keys and complete accessible names for off-screen records.

Text editing and row selection use distinct fills. Call `appearance::apply`
when a mode or palette changes. It preserves cursor blinking, window and menu
radii, disabled opacity and cell spacing. Use `appearance::layout` separately
when the user changes motion or density.

Use `progress::show(ui, fraction, label)` with a localised value in the label.
Keep its caption above the fill. The native egui progress widget uses the text
selection roles, which cannot guarantee a legible caption across a split bar.
The shared wrapper exposes the caption and numeric progress to AccessKit.

Call `appearance::install(&context)` once during context setup, before drawing
any fields. It replaces the egui text edit style provider for that context.
The provider delegates to the default style and changes the active outline
without moving the text. Read-only text keeps its transparent surface.
A host with a custom field provider or explicit frame must check its own
focus behaviour. The provider uses the `experimental` theme API of the
pinned egui 0.38.1. Recheck it when upgrading egui.

For validated palettes marked text uses the resolved accent as its fill
and the control colour as its ink. Both the marked text and the fill against
the field meet 4.5∶1 in standard modes and 7∶1 in contrast modes. Check focus
against the field and the surrounding surface at 3∶1 or better. Selected
toggles retain their fill and underline even when button frames are hidden.
Do not rely on the fill as the sole status cue.

Use `ViewTheme::scope` for pack-specific action outlines, toggle colours
and focus rings on actions and fields. In that scope, `selection::row`
paints the selected pair and a leading marker. Supply the interactive
control, selected state and accessible name in the row. Use
`selection::selected_cell` inside a selected `egui_extras` cell. Call
`ViewTheme::popup` for a detached pop-up. Modal previews inherit the
opener's view.

## Verification

Test the public widget with egui_kittest and synthetic strings. Check roles,
labels, state, keyboard and pointer events, narrow widths and 150% scaling.
For new visual details provide light and dark render evidence in a real host.
Record the operating system, scale, fonts, renderer, revision and differences.
A test of the accessibility tree cannot confirm a native reader's speech.
