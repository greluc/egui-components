//! Try keyboard selection, discrete page jumps and a host-supplied progress update.

use egui::accesskit::Role;
use egui::{Id, Key, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Density, Mode};
use flieder_egui::inputs::{Choice, Choices, InvalidScale, Scale, Slider};
use flieder_egui::{Motion, appearance, progress};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Paper {
    Portrait,
    Landscape,
}

struct Job {
    paper: Paper,
    margin: f64,
    scale: Scale,
    printed: u8,
}

fn settings(ui: &mut Ui, job: &mut Job) {
    let _palette = appearance::brand(ui.style_mut(), Mode::Light, Density::Touch, Motion::Reduced);
    let options = [
        Choice::new(Paper::Portrait, "Portrait"),
        Choice::new(Paper::Landscape, "Landscape"),
    ];
    let pages = Choices::new(Id::unique("paper"), "Paper", &options);
    if let Some(page) = pages.radio_wrapped(ui, job.paper) {
        job.paper = page;
    }
    let slider = Slider::new(Id::unique("margin"), "Margin", job.scale);
    if let Some(margin) = slider.show(ui, job.margin, |value| format!("{value} mm")) {
        job.margin = margin;
    }
    let status = format!("{} of 5 sheets printed", job.printed);
    progress::show_task(ui, f32::from(job.printed) / 5.0, "Printing", &status);
}

fn main() -> Result<(), InvalidScale> {
    let job = Job {
        paper: Paper::Portrait,
        margin: 20.0,
        scale: Scale::try_new(0.0..=45.0, 1.0)?.with_step_aligned_pages(),
        printed: 0,
    };
    let mut host = Harness::builder().build_ui_state(settings, job);
    for key in [Key::Tab, Key::ArrowRight, Key::Tab, Key::PageUp] {
        host.key_press(key);
        host.run();
    }
    assert_eq!(host.state().paper, Paper::Landscape, "second paper option");
    assert!(
        host.get_by_label("25 mm").rect().is_positive(),
        "updated margin"
    );
    host.state_mut().printed = 2;
    host.run();
    let bar = host.get_by_role_and_label(Role::ProgressIndicator, "Printing");
    assert_eq!(
        bar.accesskit_node().numeric_value(),
        Some(40.0),
        "two sheets"
    );
    Ok(())
}
