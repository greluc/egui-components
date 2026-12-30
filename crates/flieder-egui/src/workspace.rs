//! Layered work surfaces shared by native windows and embedded views.

mod card;
mod colours;
mod details;
mod diagram;
mod dock_area;
mod headings;
mod navigation_header;
mod panel_viewport;
mod surfaces;

use crate::typography;
pub use card::card;
pub use details::{Details, InspectorPlacement, Pane};
pub use diagram::{diagram, diagram_caption};
pub use dock_area::dock_area;
use egui::{Align, Layout, RichText, Ui};
pub use headings::{HeadlineSize, body, headline, kicker, measure_headline};
pub use navigation_header::NavigationHeader;
pub use panel_viewport::panel_viewport;
pub use surfaces::{header, inspector, panel, section, title};

pub use colours::colours;

pub(crate) fn summary(ui: &mut Ui, project: &str, context: &str, status: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(RichText::new(project).font(typography::semibold(ui.style())));
        if !context.is_empty() {
            ui.label(RichText::new(context).weak());
        }
    });
    if !status.is_empty() {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(status);
        });
    }
}
