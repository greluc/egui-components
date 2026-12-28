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

## Verification

Test the public widget with egui_kittest and synthetic strings. Check roles,
labels, state, keyboard and pointer events, narrow widths and 150% scaling.
For new visual details provide light and dark render evidence in a real host.
Record the operating system, scale, fonts, renderer, revision and differences.
A test of the accessibility tree cannot confirm a native reader's speech.
