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
font fallback, team defaults and host boundaries.

Use `theme_picker::show` alongside the mode control. Pass the original custom
colour and localised labels from [the shared catalogue](hosting.md). When a
colour is already selected it stays visible even without a new suggestion.
Selections survive language changes. Keep language loading outside the widget.

## Selection and progress

Text editing and row selection use distinct fills. Call `appearance::apply`
when a mode or palette changes. It preserves cursor blinking, window and menu
radii, disabled opacity and cell spacing. Use `appearance::layout` separately
when the user changes motion or density.

Use `progress::show(ui, fraction, label)` with a localised value in the label.
Keep its caption above the fill. The native egui progress widget uses the text
selection roles, which cannot guarantee a legible caption across a split bar.
The shared wrapper exposes the caption and numeric progress to AccessKit.

In egui 0.38.1 one selection stroke also draws the focused text input border.
On the dark and light contrast presets the selected text reaches 7∶1 and the
focus border at least 3∶1. The selected background itself can be below 3∶1
against the field (about 2.7–2.8∶1 for Sky and Violet). Check the selection
with the actual product input. Do not rely on the fill as the sole status cue.

## Verification

Test the public widget with egui_kittest and synthetic strings. Check roles,
labels, state, keyboard and pointer events, narrow widths and 150% scaling.
For new visual details provide light and dark render evidence in a real host.
Record the operating system, scale, fonts, renderer, revision and differences.
A test of the accessibility tree cannot confirm a native reader's speech.
