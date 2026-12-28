//! Static, polite activity announcements for operations of unknown duration.

use egui::accesskit::{Live, Role};
use egui::{Id, Label, Response, Ui, UiBuilder};

/// Shows a complete localised message without a timer or continuous repaint.
/// Keep the identifier stable while work is in progress.
pub fn show(ui: &mut Ui, id: Id, message: &str) -> Response {
    ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
        let response = ui.add(Label::new(message).wrap());
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(Role::Status);
            node.set_label(message);
            node.set_live(Live::Polite);
        });
        response
    })
    .inner
}
