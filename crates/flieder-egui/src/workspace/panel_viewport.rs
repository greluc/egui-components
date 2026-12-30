use egui::{Align, Id, Memory, ScrollArea, Ui};

use crate::workspace;

/// Keeps a single pane's titles, commands and content in the same vertical viewport.
/// Give each pane a stable, window-specific ID and a localised accessible name.
pub fn panel_viewport<R>(ui: &mut Ui, id: Id, name: &str, draw: impl FnOnce(&mut Ui) -> R) -> R {
    workspace::dock_area(ui, id, name, |ui| {
        ScrollArea::vertical()
            .id_salt(id.with("vertical"))
            .min_scrolled_height(0.0)
            .auto_shrink([false, false])
            .animated(false)
            .show(ui, |ui| {
                let result = draw(ui);
                reveal_focus(ui);
                result
            })
            .inner
    })
}

fn reveal_focus(ui: &Ui) {
    let Some(focus) = ui.memory(Memory::focused) else {
        return;
    };
    let area = ui.unique_id();
    // Read before later siblings are drawn so only this pane can scroll.
    let target = ui.ctx().viewport(|view| {
        let widgets = &view.this_pass.widgets;
        let (layer, start) = widgets.order(area)?;
        let (owner, position) = widgets.order(focus)?;
        let widget = widgets.get(focus)?;
        (layer == owner && position > start && widget.visible && widget.enabled)
            .then_some(widget.rect)
    });
    let Some(rect) = target else {
        return;
    };
    let clip = ui.clip_rect();
    let geometry = (
        focus,
        clip.size(),
        rect.height(),
        rect.top() - ui.min_rect().top(),
    );
    let changed = ui.data_mut(|data| {
        let id = area.with("focused_control");
        let previous = data.get_temp(id);
        data.insert_temp(id, geometry);
        previous != Some(geometry)
    });
    if (changed || !ui.memory(|m| m.had_focus_last_frame(focus)))
        && (rect.top() < clip.top() || rect.bottom() > clip.bottom())
    {
        ui.scroll_to_rect(rect, Some(Align::Center));
    }
}
