# Named colour samples

Use `flieder_egui::status::swatch` beside a visible, translated name.
Give each sample a stable ID derived from its record key. Keep the name,
colour mapping and any separate activity indicator in the application.

```rust
use egui::{Color32, Id, Stroke, Ui};
use flieder_egui::status;

fn sample(ui: &mut Ui, key: u64, name: &str, colours: &[Color32], edge: Color32) {
    ui.horizontal(|ui| {
        let id = Id::unique(("sample", key));
        let _image = status::swatch(ui, id, name, 10.0, colours, Stroke::new(1.0, edge));
        ui.label(name);
    });
}
```

One colour fills the circle. Multiple colours form a diagonal gradient
from top left to bottom right with equally spaced stops in slice order.
The border lies inside the supplied diameter. Both sizes use logical
points. The sample shrinks to the available width and respects the
parent clip. A disabled row preserves the data colours.

A valid sample returns `Some(Response)` and exposes a named AccessKit
image without a click action, tab stop or live announcement. Invalid
input returns `None` and reserves no space. Supply a non-blank name,
1 to 65,535 colours, a finite positive diameter and a finite border width
from zero up to, but excluding, half the fitted diameter. The application
chooses how to show missing data.
