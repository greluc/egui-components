//! Header visibility and cell identity across a dock resize.

use egui::accesskit::Role;
use egui::{Id, Key, Rect, Ui, UiBuilder};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{Collection, Column, DataError, Selection, State};
use flieder_egui::design::{Mode, Palette};
use flieder_egui::{Density, Motion, ViewTheme, workspace};

struct Monitor {
    rows: State<u32>,
    width: f32,
    columns: usize,
    opened: Option<u32>,
    density: Density,
    clip: Option<Rect>,
}

fn monitor(ui: &mut Ui, state: &mut Monitor) {
    ViewTheme::new(Palette::brand(Mode::Dark), state.density, Motion::Reduced)
        .apply(ui.style_mut());
    let bounds = Rect::from_min_size(egui::pos2(392.0, 168.0), egui::vec2(state.width, 286.0));
    let panel = &mut ui.new_child(UiBuilder::new().max_rect(bounds));
    workspace::dock_area(panel, Id::unique("dock"), "Activity", |ui| {
        let columns = [
            Column::new("Time"),
            Column::new("Direction"),
            Column::new("Message"),
            Column::new("Source"),
        ];
        let columns = columns.get(..state.columns).unwrap_or(&columns);
        let ui =
            &mut ui.new_child(UiBuilder::new().max_rect(bounds.shrink2(egui::vec2(12.0, 0.0))));
        if let Some(clip) = state.clip {
            ui.shrink_clip_rect(clip);
        }
        let result = Collection::table(Id::unique("events"), "Events", columns)
            .cell_navigation()
            .show(ui, &mut state.rows, |key, column| format!("{key}.{column}"));
        assert!(result.sort.is_none(), "plain headings cannot sort");
        if result.opened.is_some() {
            state.opened = result.opened;
        }
    });
}

fn window(
    columns: usize,
    scale: f32,
    density: Density,
) -> Result<Harness<'static, Monitor>, DataError> {
    let mut rows = State::new(Selection::Single);
    rows.set_rows([10, 20, 30])?;
    Ok(Harness::builder()
        .with_size([1100.0, 600.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            monitor,
            Monitor {
                rows,
                width: 600.0,
                columns,
                opened: None,
                density,
                clip: None,
            },
        ))
}

#[test]
fn the_partial_heading_ends_at_the_visible_panel_edge() -> Result<(), DataError> {
    let mut host = window(3, 1.5, Density::Comfortable)?;
    host.set_size(egui::vec2(800.0, 600.0));
    host.state_mut().width = 125.0;
    host.run();
    let dock = host.get_by_role_and_label(Role::Group, "Activity").rect();
    let heading = host.get_by_role_and_label(Role::ColumnHeader, "Message");
    let bounds = heading.rect();
    assert!(
        bounds.is_positive() && dock.contains_rect(bounds),
        "{bounds:?} in {dock:?}"
    );
    let grid = host.get_by_role_and_label(Role::Grid, "Events");
    assert!(grid.rect().contains_rect(bounds) && dock.contains_rect(grid.rect()));
    assert!(grid.accesskit_node().data().clips_children());
    assert_eq!(heading.accesskit_node().data().column_index(), Some(2));
    Ok(())
}

#[test]
fn compact_and_expanded_layouts_keep_the_selected_cell_and_enter_target() -> Result<(), DataError> {
    for columns in [2, 3, 4] {
        for density in [Density::Compact, Density::Comfortable, Density::Touch] {
            for scale in [1.5, 2.0] {
                let mut host = window(columns, scale, density)?;
                for key in [Key::Tab, Key::ArrowDown, Key::Space, Key::ArrowRight] {
                    press(&mut host, key);
                }
                let initial = host
                    .get_by_role_and_label(Role::GridCell, "20.1")
                    .accesskit_node()
                    .id();
                for (width, filter) in [(600.0, false), (96.0, true), (600.0, false)] {
                    host.state_mut().width = width;
                    host.run();
                    let dock = host.get_by_role_and_label(Role::Group, "Activity").rect();
                    let cell = host.get_by_role_and_label(Role::GridCell, "20.1");
                    assert_eq!(cell.accesskit_node().id(), initial, "stable cell");
                    assert!(cell.is_focused(), "cell at {width}");
                    assert!(host.state().rows.is_selected(20), "selected object");
                    assert!(
                        dock.contains_rect(cell.rect()),
                        "{:?} at {width}",
                        cell.rect()
                    );
                    let heading = host.get_by_role_and_label(Role::ColumnHeader, "Direction");
                    assert!(dock.contains_rect(heading.rect()), "active heading");
                    if filter {
                        host.state_mut().rows.set_rows([5, 10, 20, 30, 40])?;
                        host.run();
                        host.state_mut().rows.set_rows([20, 30, 40])?;
                        host.run();
                        assert!(
                            host.get_by_role_and_label(Role::GridCell, "20.1")
                                .is_focused()
                        );
                    }
                    press(&mut host, Key::Enter);
                    assert_eq!(host.state_mut().opened.take(), Some(20), "same object");
                }
            }
        }
    }
    Ok(())
}

fn press(host: &mut Harness<'_, Monitor>, key: Key) {
    host.key_press(key);
    host.run();
}

#[test]
fn offscreen_headings_keep_their_names_and_are_revealed_from_the_keyboard() -> Result<(), DataError>
{
    for scale in [1.5, 2.0] {
        let mut host = window(4, scale, Density::Touch)?;
        host.state_mut().width = 96.0;
        host.run();
        let last = host.get_by_role_and_label(Role::ColumnHeader, "Source");
        let grid = host.get_by_role(Role::Grid).rect();
        assert_eq!(
            last.rect().x_range(),
            egui::emath::Rangef::point(grid.right())
        );
        let id = last.accesskit_node().id();
        press(&mut host, Key::Tab);
        press(&mut host, Key::ArrowUp);
        for name in ["Time", "Direction", "Message", "Source"] {
            let header = host.get_by_role_and_label(Role::ColumnHeader, name);
            assert!(header.is_focused(), "{name}");
            let grid = host.get_by_role_and_label(Role::Grid, "Events").rect();
            let rect = header.rect();
            assert!(grid.contains_rect(rect), "{name} at {rect:?} in {grid:?}");
            assert!(
                rect.width() >= Density::Touch.target(),
                "{name} at {rect:?}"
            );
            if name == "Source" {
                assert_eq!(id, header.accesskit_node().id());
            } else {
                press(&mut host, Key::ArrowRight);
            }
        }
        press(&mut host, Key::Enter);
        assert!(host.state().opened.is_none());
        press(&mut host, Key::ArrowLeft);
        press(&mut host, Key::ArrowDown);
        assert!(
            host.get_by_role_and_label(Role::GridCell, "10.2")
                .is_focused()
        );
    }
    Ok(())
}

#[test]
fn the_parent_can_scroll_vertically_and_restrict_the_visible_width() -> Result<(), DataError> {
    let mut host = window(4, 1.5, Density::Comfortable)?;
    let mut clip = Rect::from_min_size(egui::pos2(422.0, 262.0), egui::vec2(96.0, 160.0));
    host.state_mut().clip = Some(clip);
    host.run();
    let first = host
        .get_by_role_and_label(Role::ColumnHeader, "Time")
        .rect();
    assert!(first.bottom() < clip.top() && first.is_positive());
    assert!(clip.x_range().contains(first.left()));
    clip.min.y = 168.0;
    host.state_mut().clip = Some(clip);
    host.run();
    for key in [
        Key::Tab,
        Key::ArrowUp,
        Key::ArrowRight,
        Key::ArrowRight,
        Key::ArrowRight,
    ] {
        press(&mut host, key);
    }
    let last = host.get_by_role_and_label(Role::ColumnHeader, "Source");
    assert!(last.is_focused());
    assert!(
        clip.contains_rect(last.rect()) && last.rect().width() >= Density::Comfortable.target()
    );
    Ok(())
}
