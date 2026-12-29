use crate::Action;
use egui::{Id, Ui};

/// Zero-based navigation requests for host-loaded results.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Pagination<'a> {
    id: Id,
    labels: [&'a str; 4],
}
impl<'a> Pagination<'a> {
    /// Supplies first, previous, next and last labels in reading order.
    pub const fn new(id: Id, labels: [&'a str; 4]) -> Self {
        Self { id, labels }
    }
    /// Returns a valid destination only when the current page is available.
    pub fn show(self, ui: &mut Ui, page: u64, pages: u64, status: &str) -> Option<u64> {
        let last = pages.saturating_sub(1);
        let targets = [0, page.saturating_sub(1), page.saturating_add(1), last];
        ui.horizontal_wrapped(|ui| {
            let mut next = None;
            for (index, (label, target)) in self.labels.into_iter().zip(targets).enumerate() {
                if index == 2 {
                    ui.label(status);
                }
                let enabled = page < pages && target < pages && target != page;
                if ui
                    .add_enabled(enabled, Action::toolbar(self.id.with(index), label))
                    .clicked()
                {
                    next = Some(target);
                }
            }
            next
        })
        .inner
    }
}
