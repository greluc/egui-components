//! Docked tabs with separate selection, keyboard focus and separator cues.

use egui::Style;
use egui_dock::Style as DockStyle;

/// Derives the tab strip and split handles from the current host style.
#[must_use]
pub fn style(style: &Style) -> DockStyle {
    let mut dock = DockStyle::from_egui(style);
    let visual = &style.visuals;
    let target = style.spacing.interact_size;
    let focus = visual.widgets.active.bg_stroke.color;
    dock.main_surface_border_stroke = visual.window_stroke;
    dock.separator.color_idle = visual.window_stroke.color;
    dock.separator.color_hovered = focus;
    dock.separator.color_dragged = focus;
    dock.tab_bar.bg_fill = visual.panel_fill;
    dock.tab_bar.height = target.y;
    dock.tab_bar.show_scroll_bar_on_overflow = true;
    dock.tab.minimum_width = Some(target.x);
    dock.tab.hline_below_active_tab_name = true;
    dock.tab.tab_body.bg_fill = visual.window_fill;
    dock.tab.inactive.bg_fill = visual.panel_fill;
    dock.tab.inactive.text_color = visual.text_color();
    dock.tab.hovered.bg_fill = visual.widgets.inactive.bg_fill;
    dock.tab.hovered.text_color = visual.text_color();
    for tab in [&mut dock.tab.active, &mut dock.tab.focused] {
        tab.bg_fill = visual.widgets.active.bg_fill;
        tab.text_color = visual.text_color();
    }
    for tab in [
        &mut dock.tab.inactive_with_kb_focus,
        &mut dock.tab.active_with_kb_focus,
        &mut dock.tab.focused_with_kb_focus,
    ] {
        tab.outline_color = focus;
        tab.text_color = visual.text_color();
    }
    dock.overlay.button_border_stroke = visual.window_stroke;
    dock.overlay.button_color = visual.widgets.inactive.bg_fill;
    dock.overlay.selection_color = focus;
    dock
}
