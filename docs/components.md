# Component contract

## API and theme

A widget borrows its content for a frame. Callers own state and reconcile
events after drawing. Use the same egui version in the application and library.
Enable native AccessKit in the window host and configure fonts there.

The host maps semantic states to tokens, including high contrast palettes,
spacing, corners, density and text styles. Base dimensions on logical points
and available space. Honour reduced motion. Give each interactive control an
accessible name, keyboard operation, visible focus and a stable identity
independent of translation, order and label changes.

## Notice

Set `Notice::with_id` with a stable, viewport-unique ID per condition. The message
wraps to the available width. The returned response covers the frame. The
child carries the full message and the live announcement.

| Severity | AccessKit role | Priority |
| --- | --- | --- |
| Warning | Status | Polite |
| Error | Alert | Assertive |

Keep concurrent conditions visible. Use meaningful wording even without
colour. Supply the translated text and matching surface tokens together.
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

For an unknown duration, call `status::show` with a stable task identity and
a complete localised sentence or `Message::Busy`. It sets polite status
semantics without continuous repaint. Coalesce frequent updates.

## Selection and progress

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
