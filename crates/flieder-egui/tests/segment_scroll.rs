//! Focus and scroll stability at fractional toolbar edges.

use egui::accesskit::Role;
use egui::{Id, Key, Rect, ScrollArea, Shape, StrokeKind, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::{Mode, metrics};
use flieder_egui::segmented::{self, Kind, Segment};
use flieder_egui::{Density, Motion, appearance, responsive, workspace};

struct Selection {
    selected: u8,
    clip: Rect,
    offset: f32,
    before: f32,
}

fn toolbar(
    scale: f32,
    motion: Motion,
    overflow: bool,
    label: &'static str,
) -> Harness<'static, Selection> {
    let builder = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_pixels_per_point(scale)
        .with_max_steps(60);
    builder.build_ui_state(
        move |ui, state: &mut Selection| {
            let _palette = appearance::brand(ui.style_mut(), Mode::Dark, Density::Compact, motion);
            workspace::body(ui, |ui| {
                workspace::headline(ui, "Collection", "Images", 0.0, |_| {});
                ui.spacing_mut().item_spacing = egui::Vec2::splat(12.0);
                // Place the clip edge a quarter of a pixel below the snapped content.
                let y = ui.cursor().top() * scale;
                ui.add_space((y.ceil() + 0.25 - y) / scale);
                let width = responsive::scroll_space(ui).x;
                let limit = ui.ctx().content_rect().height() * 0.2;
                let area = ScrollArea::both()
                    .max_height(limit)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        state.clip = ui.clip_rect();
                        ui.set_max_width(width);
                        ui.add_space(state.before);
                        options(ui, state, label);
                        if overflow {
                            ui.add_space(2.0 * limit);
                        }
                    });
                state.offset = area.state.clamped_offset().y;
            });
        },
        Selection {
            selected: 0,
            clip: Rect::NOTHING,
            offset: 0.0,
            before: 0.0,
        },
    )
}

fn options(ui: &mut Ui, state: &mut Selection, label: &str) {
    let mut tools = responsive::Toolbar::new(ui, Id::unique("options"));
    tools.group(Id::unique("source"), 420.0, |ui| {
        ui.label("Options");
        if let Some(key) = segmented::show(
            ui,
            Id::unique("options-group"),
            "Options",
            Kind::Text,
            state.selected,
            &[Segment::new(0, "Default"), Segment::new(1, label)],
        ) {
            state.selected = key;
        }
    });
    let _layout = tools.finish();
}

#[test]
fn selecting_at_the_scroll_limit_stops_repainting() {
    for scale in [1.0, 1.5] {
        for motion in [Motion::Standard, Motion::Reduced] {
            for overflow in [false, true] {
                for label in ["Ships", "1024 px wide"] {
                    let mut host = toolbar(scale, motion, overflow, label);
                    let option = host.get_by_role_and_label(Role::RadioButton, label);
                    assert!(
                        option.rect().top() < host.state().clip.top(),
                        "fractional clip"
                    );
                    option.click();
                    host.run();
                    let option = host.get_by_role_and_label(Role::RadioButton, label);
                    assert_eq!(host.state().selected, 1, "selection accepted");
                    assert!(option.is_focused(), "focus stays on {label}");
                    let visible = host.state().clip.expand(0.5 / scale);
                    assert!(visible.contains_rect(option.rect()), "visible option");
                    assert!(
                        host.output().shapes.iter().any(|clip| matches!(&clip.shape,
                            Shape::Rect(frame) if frame.stroke_kind == StrokeKind::Outside
                                && frame.rect.contains(option.rect().center())
                                && frame.stroke.width >= f32::from(metrics::FOCUS_WIDTH)
                                && visible.contains_rect(frame.visual_bounding_rect())
                        )),
                        "the entire focus ring is visible for {label}"
                    );
                    assert!(host.state().offset.abs() < f32::EPSILON, "no scroll drift");
                    host.key_press(Key::ArrowLeft);
                    host.run();
                    assert!(host.get_by_label("Default").is_focused(), "arrow focus");
                    assert_eq!(host.state().selected, 1, "moving focus keeps the selection");
                }
            }
        }
    }
}

#[test]
fn moving_the_focused_toolbar_out_of_view_reveals_it_again() {
    for scale in [1.0, 1.5] {
        for motion in [Motion::Standard, Motion::Reduced] {
            let mut host = toolbar(scale, motion, true, "Ships");
            host.get_by_label("Ships").click();
            host.run();
            host.state_mut().before = 250.0;
            host.run();
            let option = host.get_by_label("Ships");
            assert!(option.is_focused(), "focus stays after reflow");
            assert!(
                host.state().offset > 0.0,
                "scroll to the displaced selection"
            );
            assert!(
                host.state().clip.contains_rect(option.rect()),
                "fully visible after reflow"
            );
        }
    }
}
