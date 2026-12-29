use crate::{Action, Field};
use egui::{Color32, DragValue, Id, Ui};

/// Three editable sRGB bytes with a separate host-supplied reset colour.
#[derive(Clone, Copy)]
#[must_use]
pub struct Channels<'a> {
    id: Id,
    names: [&'a str; 3],
}
impl<'a> Channels<'a> {
    /// Supplies stable control identities and translated channel names.
    pub const fn new(id: Id, names: [&'a str; 3]) -> Self {
        Self { id, names }
    }
    /// Previews uncorrected bytes and returns only explicit changes.
    pub fn show(
        self,
        ui: &mut Ui,
        current: [u8; 3],
        original: [u8; 3],
        reset: &str,
    ) -> Option<[u8; 3]> {
        let mut next = current;
        ui.horizontal_wrapped(|ui| {
            for (index, (name, byte)) in self.names.into_iter().zip(&mut next).enumerate() {
                let control = DragValue::new(byte).range(0..=255);
                ui.add(Field::new(self.id.with(index), name, control).side_label());
            }
            if ui
                .add(Action::toolbar(self.id.with("reset"), reset))
                .clicked()
            {
                next = original;
            }
            let [r, g, b] = next;
            let (rect, _) =
                ui.allocate_exact_size(ui.spacing().interact_size, egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, 0, Color32::from_rgb(r, g, b));
        });
        (current != next).then_some(next)
    }
}
