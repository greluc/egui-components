use egui::accesskit::Role;
use egui::{Key, Rect, Response, Ui};

use super::target::Target;
use super::tile::Tile;
use super::{Item, keyboard};
use crate::ControlLayout;

pub(super) struct MenuRow {
    pub(super) tile: Tile,
    pub(super) rect: Rect,
    pub(super) help: Option<Rect>,
}

impl MenuRow {
    pub(super) fn allocate<K>(
        ui: &mut Ui,
        layout: &ControlLayout,
        entry: &Item<'_, K>,
        width: f32,
        help: bool,
    ) -> Self {
        let gap = layout.size.gap;
        let target = layout.minimum;
        let beside = help && width >= target.x.mul_add(2.0, gap);
        let caption = if beside {
            width - target.x - gap
        } else {
            width
        };
        let tile = Tile::menu(ui, layout, entry, caption);
        let (_, mut rect) = ui.allocate_space(egui::vec2(width, tile.size.y));
        let help = help.then(|| {
            if beside {
                let corner = rect.right_top() - egui::vec2(target.x, 0.0);
                rect.set_width(caption);
                Rect::from_min_size(corner, target)
            } else {
                ui.allocate_space(egui::vec2(width, target.y)).1
            }
        });
        Self { tile, rect, help }
    }
}

pub(super) fn requested(
    ui: &Ui,
    layout: &ControlLayout,
    owner: &Response,
    rect: Rect,
    name: &str,
    command: &str,
) -> bool {
    let id = owner.id.with("explain");
    let target = Target {
        id,
        rect,
        stop: Some(id),
        role: Role::Button,
        draggable: false,
    };
    let response =
        Tile::new(ui, layout, "?", rect.width()).show(ui, target, &Item::command((), name), None);
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_description(command);
        node.set_keyboard_shortcut("F1");
    });
    response.clicked() || (owner.has_focus() && keyboard::take(ui, Key::F1))
}
