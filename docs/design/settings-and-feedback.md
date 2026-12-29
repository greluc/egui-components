# Settings and feedback

The [runnable example](../../crates/flieder-egui/examples/settings_and_feedback.rs)
uses only the public API of `flieder-egui`. No optional feature is required.
The calls described here extend the controls available in 0.4.1.
Use stable viewport-local IDs and the host's translated text throughout.

```powershell
cargo run --locked -p flieder-egui --example settings_and_feedback
```

## Settings

Use `inputs::Setting::new(id, label).with_hint(hint)` for a visible
explanation below a checkbox or switch. Pass `None` to remove both
the explanation and the AccessKit description. Blank hints are ignored.
The caption stays part of the hit area. Space and clicking the caption
each send one request. The host applies the returned value.

```rust
use egui::accesskit::Toggled;
use egui::{Id, Ui};
use flieder_egui::inputs::Setting;

fn edit(ui: &mut Ui, id: Id, all: &mut Toggled, reduced: &mut bool) {
    let rows = Setting::new(id.with("rows"), "Show all rows")
        .with_hint(Some("Include rows outside the filter."));
    if let Some(value) = rows.check(ui, *all) {
        *all = value.into();
    }
    let motion = Setting::new(id.with("motion"), "Reduce motion")
        .with_hint(Some("Applies immediately."));
    if let Some(value) = motion.switch(ui, *reduced) {
        *reduced = value;
    }
}
```

`inputs::check` remains available for a checkbox without a hint. Both
checkbox paths expose `Toggled::Mixed` until the host accepts a value.
Activating a mixed checkbox requests `true`. A switch has the AccessKit
role `Switch` with a binary state. Use it for an immediate preference,
such as following system colours or reducing motion. The host decides
how to interpret an unavailable platform report or a forced preference.
Wrap the control in `ui.add_enabled_ui(false, …)` to disable interaction
and retain its explanation.

## A persistent notice with answers

Build a `Notice` with the view's palette, a stable condition ID and a
localised message. Pass a group name and distinct stable answer keys to
`show_actions`. Only the message is live. It follows the existing warning
or error priority. The buttons wrap and retain their identities when the
host changes their order or labels.

```rust
use egui::{Id, Ui};
use flieder_egui::inputs::Choice;
use flieder_egui::{Notice, NoticeStyle, Severity};

fn answer(ui: &mut Ui, id: Id, style: NoticeStyle, focus: bool) -> Option<u8> {
    let replies = [Choice::new(1, "Keep changes"), Choice::new(2, "Restore defaults")];
    let mut notice = Notice::new("This view has local changes.", Severity::Warning, style)
        .with_id(id);
    if focus {
        notice = notice.focus_first();
    }
    notice.show_actions(ui, "View preferences", &replies)
}
```

Call `focus_first()` on the frame of a deliberate focus request. A disabled
answer is skipped. Handle the returned key once and keep the notice on
screen for as long as its condition applies. A passive `ui.add(notice)`
keeps the existing message-only presentation. Keep notices separate from
the [protected surface](protected-surface.md).

## Timed updates

Keep a `status::Queue` in the host for each view. Enqueue each localised
message once. Call `show_toast` on every frame with a stable ID, translated
close action and the host's timeout. Each occurrence gets its own polite
status node and full timeout, even when two texts are identical. Pending
messages wait for the preceding message to close.

```rust
use std::time::Duration;
use egui::{Id, Ui};
use flieder_egui::status::{Queue, ToastOutcome};

fn feedback(ui: &Ui, queue: &mut Queue, focus: bool) -> Option<ToastOutcome> {
    if focus {
        queue.focus_toast();
    }
    queue.show_toast(ui, Id::unique("updates"), "Dismiss", Duration::from_secs(8))
}
```

The overlay sits at the lower right of the clipped view. Leave room for
the close action and a line of text. Use a view outside protected controls.
Opening leaves focus alone. Call `focus_toast()` once to focus the close
button. While it has focus, use Home, End, Page Up or Page Down to read
long text. Escape closes the toast and restores the previous focus.
Hovering anywhere over the toast or focusing the close button pauses
elapsed time. On leaving, the remaining time resumes.

An empty queue returns `None`. A toast returns `Visible` while open and
`Dismissed` or `Expired` once when it closes. Use a separate queue for
passive `Queue::show` updates, which still advance one event per frame.

## Verification

Run the following checks with the pinned Rust toolchain on Windows.

```powershell
cargo test --locked -p flieder-egui --test settings --test notice_actions --test toast
cargo test --locked -p flieder-egui --test input_choices --test notice --test status_queue
cargo test --locked -p flieder-egui --test toast --features noto-sans
```

The tests use egui 0.38.1 with synthetic input and the default fonts.
The long toast also runs with the bundled Noto Sans faces.
They inspect AccessKit roles and identities, hit areas, keyboard and pointer
paths, time supplied to egui, and narrow layouts at up to 300% text.
The large-text checks cover all four modes, reduced motion and 1.5 or
2 pixels per point. Verify physical input and native screen reader speech
in the host before adoption.
