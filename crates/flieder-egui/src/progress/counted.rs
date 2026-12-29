use crate::status;
use egui::{Id, Response, Ui, UiBuilder};

/// A bounded amount with a whole display percentage and independent fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Count {
    percent: u8,
    fraction: f32,
}
impl Count {
    /// Returns no measurement for an empty or unknown total.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "Only the painted fill uses a floating-point ratio"
    )]
    pub fn new(done: u64, total: u64) -> Option<Self> {
        let done = done.min(total);
        let percent =
            u8::try_from((u128::from(done) * 100).checked_div(u128::from(total))?).ok()?;
        let fraction = if done == total {
            1.0
        } else {
            (done as f32 / total as f32).min(1.0_f32.next_down())
        };
        Some(Self { percent, fraction })
    }
    /// Returns completed whole percentage points without rounding up.
    #[must_use]
    pub const fn percent(self) -> u8 {
        self.percent
    }
    /// Returns the continuous fill, reaching one only at completion.
    #[must_use]
    pub const fn fraction(self) -> f32 {
        self.fraction
    }
}

/// The host supplies the current phase and translated status.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Task<'a> {
    /// No total or first sample yet.
    Waiting(&'a str),
    /// The status uses the whole percentage from the count.
    Running(Count, &'a str),
    /// The host has requested cancellation.
    Cancelling(&'a str),
    /// A persistent failure with a host-supplied explanation.
    Failed(&'a str),
}

/// Shows one named task with a numeric value only while measured.
pub fn task(ui: &mut Ui, id: Id, name: &str, phase: Task<'_>) -> Response {
    match phase {
        Task::Running(count, text) => {
            ui.scope_builder(UiBuilder::new().scope_id(id), |ui| {
                let response = super::show_task(ui, count.fraction(), name, text);
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_numeric_value(f64::from(count.percent()));
                });
                response
            })
            .inner
        }
        Task::Waiting(text) | Task::Cancelling(text) | Task::Failed(text) => {
            let response = status::show_named(ui, id, text, name);
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_value(text));
            response
        }
    }
}
