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

Use one `ui.push_id` scope per condition with a stable caller ID. The message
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

## Verification

Test the public widget with egui_kittest and synthetic strings. Check roles,
labels, state, keyboard and pointer events, narrow widths and 150% scaling.
For new visual details provide light and dark render evidence in a real host.
Record the operating system, scale, fonts, renderer, revision and differences.
A test of the accessibility tree cannot confirm a native reader's speech.
