# egui-components

Small, accessible Rust widgets shared by desktop applications. The host chooses
the renderer, fonts, theme and language. This library depends on egui 0.38.1
and works without a window or graphics device in tests.

## Start here

```rust
use egui_components::{Notice, NoticeStyle, Severity};

fn warning(ui: &mut egui::Ui, message: &str, theme: NoticeStyle) {
    ui.push_id("sync-warning", |ui| {
        ui.add(Notice::new(message, Severity::Warning, theme));
    });
}
```

A warning announces politely. An error interrupts. Reserve separate identities
for simultaneous notices. A host should remove the notice when the condition clears.

See the [component contract](docs/components.md), [design decision](docs/adr/0001-library.md),
[development checks](CONTRIBUTING.md), [changes](CHANGELOG.md) and [release process](docs/release.md).
Report problems using the [security policy](SECURITY.md) or public issue forms as appropriate.

## Licence

Choose either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
