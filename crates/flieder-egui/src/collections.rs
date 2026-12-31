//! Virtual tables, lists and trees with a host-owned view state.

use egui::cache::FramePublisher;
use egui::{Id, Ui, ViewportId};

mod cell;
mod collection;
mod column;
mod frame;
mod geometry;
mod header;
mod keyboard;
mod projection;
mod request;
mod row;
mod row_menu;
mod state;
mod viewport;
mod widths;

pub use cell::Cell;
pub use collection::{Collection, Outcome};
pub use column::{Column, Direction, InvalidWeight, Sort};
pub use frame::IndexedFrame;
pub use projection::DataError;
pub use request::{RangeMode, Request};
pub use row_menu::{MenuPlace, RowMenu};
pub use state::{Selection, State};

struct ActiveDescendant {
    item: Id,
    pass: u64,
}

type ActiveItems = FramePublisher<(ViewportId, Id), ActiveDescendant>;

fn record_active(ui: &Ui, owner: Id, item: Id) {
    let key = (ui.ctx().viewport_id(), owner);
    let pass = ui.ctx().cumulative_pass_nr();
    ui.memory_mut(|memory| {
        let items = memory.caches.cache::<ActiveItems>();
        items.set(key, ActiveDescendant { item, pass });
    });
}

pub(crate) fn active_descendant(ui: &Ui, owner: Id) -> Option<Id> {
    let key = (ui.ctx().viewport_id(), owner);
    let pass = ui.ctx().cumulative_pass_nr();
    ui.memory_mut(|memory| {
        // A frame publisher also retains the previous pass, even for a removed row.
        let active = memory.caches.cache::<ActiveItems>().get(&key)?;
        (active.pass == pass).then_some(active.item)
    })
}
