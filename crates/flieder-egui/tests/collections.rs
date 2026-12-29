//! Public contracts for virtual collections.

use std::error::Error;

use egui::accesskit::{Role, SortDirection};
use egui::{Id, Key, Modifiers, ScrollArea, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{Collection, Column, DataError, Direction, Selection, Sort, State};
use flieder_egui::design::Mode;
use flieder_egui::{Density, Motion, appearance};

struct Model {
    rows: State<u32>,
    calls: usize,
}

fn table(ui: &mut Ui, model: &mut Model) {
    let _palette = appearance::brand(
        ui.style_mut(),
        Mode::DarkContrast,
        Density::Touch,
        Motion::Reduced,
    );
    model.calls = 0;
    let columns = [
        Column::new("Name").sortable("Name ascending", "Name descending"),
        Column::new("Count").numeric(),
    ];
    let outcome = Collection::table(Id::unique("items"), "Items", &columns)
        .max_height(240.0)
        .show(ui, &mut model.rows, |key, column| {
            model.calls += 1;
            if column == 0 {
                format!("Item {key}")
            } else {
                key.to_string()
            }
        });
    if let Some(sort) = outcome.sort {
        model.rows.sort_by(sort, u32::cmp);
    }
}

#[test]
fn virtual_table_focus_reaches_the_last_object() -> Result<(), Box<dyn Error>> {
    let mut rows = State::new(Selection::Multiple);
    rows.set_rows(0..100_000)?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(table, Model { rows, calls: 0 });
    assert!(host.state().calls <= 12, "query visible cells only");
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::End);
    host.run();
    host.key_press(Key::Space);
    host.run();
    assert_eq!(host.state().rows.current(), Some(99_999));
    assert!(host.state().rows.is_selected(99_999), "select last row");
    let grid = host.get_by_role(Role::Grid);
    assert!(
        grid.accesskit_node().is_focused_in_tree(),
        "single composite tab stop"
    );
    assert_eq!(grid.accesskit_node().data().row_count(), Some(100_000));
    let row = host.get_by_role_and_label(Role::Row, "Item 99999");
    assert_eq!(row.accesskit_node().data().row_index(), Some(99_999));
    assert_eq!(row.accesskit_node().position_in_set(), Some(99_999));
    assert_eq!(grid.accesskit_node().size_of_set(), Some(100_000));
    assert_eq!(row.accesskit_node().is_selected(), Some(true));
    assert!(row.is_focused(), "active descendant has logical focus");
    assert_eq!(
        grid.accesskit_node()
            .active_descendant()
            .map(|node| node.id()),
        Some(row.accesskit_node().id())
    );
    let cell = host.get_by_role_and_label(Role::GridCell, "99999");
    assert_eq!(cell.accesskit_node().is_selected(), Some(true));
    assert_eq!(cell.accesskit_node().data().column_index(), Some(1));
    assert_eq!(cell.accesskit_node().data().row_index(), Some(99_999));
    assert_eq!(
        cell.accesskit_node().parent().map(|parent| parent.id()),
        Some(row.accesskit_node().id())
    );
    host.key_press(Key::PageUp);
    host.run();
    assert_eq!(host.state().rows.current(), Some(99_996));
    host.key_press(Key::PageDown);
    host.run();
    assert_eq!(host.state().rows.current(), Some(99_999));
    host.key_press(Key::Home);
    host.run();
    assert_eq!(host.state().rows.current(), Some(0));
    Ok(())
}

#[test]
fn stable_identity_survives_sort_and_filter() -> Result<(), Box<dyn Error>> {
    let mut rows = State::new(Selection::Multiple);
    rows.set_rows(0..20)?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(table, Model { rows, calls: 0 });
    let row = host.get_by_role_and_label(Role::Row, "Item 1");
    let identity = row.accesskit_node().id();
    row.click();
    host.run();
    assert!(host.state().rows.is_selected(1), "pointer selects one");
    host.get_by_role_and_label(Role::ColumnHeader, "Name")
        .click();
    host.run();
    let heading = host.get_by_role_and_label(Role::ColumnHeader, "Name ascending");
    assert_eq!(
        heading.accesskit_node().sort_direction(),
        Some(SortDirection::Ascending)
    );
    heading.click_accesskit();
    host.run();
    assert_eq!(
        host.get_by_role_and_label(Role::ColumnHeader, "Name descending")
            .accesskit_node()
            .sort_direction(),
        Some(SortDirection::Descending)
    );
    let row = host.get_by_role_and_label(Role::Row, "Item 1");
    assert_eq!(row.accesskit_node().id(), identity);
    assert_eq!(row.accesskit_node().position_in_set(), Some(18));
    assert_eq!(row.accesskit_node().is_selected(), Some(true));
    host.state_mut().rows.set_rows((5..20).rev())?;
    host.run();
    assert!(host.state().rows.is_selected(1), "retain hidden selection");
    host.state_mut().rows.set_rows((0..20).rev())?;
    host.run();
    assert_eq!(host.state().rows.current(), Some(1));
    assert_eq!(
        host.get_by_role_and_label(Role::Row, "Item 1")
            .accesskit_node()
            .id(),
        identity
    );
    Ok(())
}

#[test]
fn keyboard_range_toggle_and_typing_share_one_cursor() -> Result<(), Box<dyn Error>> {
    let mut list = State::new(Selection::Multiple);
    list.set_rows(["Alpha", "Beta", "Gamma", "Delta"])?;
    let mut host = Harness::builder().build_ui_state(
        |ui, state| {
            let _palette = appearance::brand(
                ui.style_mut(),
                Mode::Light,
                Density::Comfortable,
                Motion::Reduced,
            );
            Collection::list(Id::unique("alphabet"), "Alphabet")
                .max_height(160.0)
                .show(ui, state, |key, _| key);
            ui.button("Done").on_hover_text("Continue");
        },
        list,
    );
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::Space);
    host.run();
    for _ in 0..2 {
        host.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
        host.run();
    }
    assert_eq!(host.state().selected().count(), 3);
    host.key_press_modifiers(Modifiers::COMMAND, Key::Space);
    host.run();
    assert_eq!(host.state().selected().count(), 2);
    assert_eq!(
        host.get_by_role_and_label(Role::ListBoxOption, "Gamma")
            .accesskit_node()
            .is_selected(),
        Some(false)
    );
    host.get_by_role(Role::ListBox).type_text("dEl");
    host.run();
    assert_eq!(host.state().current(), Some("Delta"));
    host.key_press(Key::Tab);
    host.run();
    assert!(host.get_by_label("Done").is_focused(), "one tab stop");
    Ok(())
}

#[test]
fn tree_disclosure_levels_and_parent_navigation() -> Result<(), Box<dyn Error>> {
    let mut tree = State::new(Selection::Single);
    tree.set_tree([
        ("Root", 0),
        ("Second", 1),
        ("First", 1),
        ("Leaf", 2),
        ("Other", 0),
    ])?;
    tree.sort_by(
        Sort {
            column: 0,
            direction: Direction::Ascending,
        },
        Ord::cmp,
    );
    tree.focus("Root");
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(
            |ui, state| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::LightContrast,
                    Density::Touch,
                    Motion::Reduced,
                );
                Collection::tree(Id::unique("groups"), "Groups").show(ui, state, |key, _| key);
            },
            tree,
        );
    host.key_press(Key::Tab);
    host.run();
    let root = host.get_by_role_and_label(Role::TreeItem, "Root");
    let left = root.rect().left();
    assert_eq!(root.accesskit_node().data().is_expanded(), Some(false));
    for _ in 0..2 {
        host.key_press(Key::ArrowRight);
        host.run();
    }
    let child = host.get_by_role_and_label(Role::TreeItem, "First");
    assert_eq!(child.accesskit_node().level(), Some(1));
    assert!(
        (child.rect().left() - left - 16.0).abs() < 0.01,
        "one level of indentation"
    );
    assert_eq!(host.state().current(), Some("First"));
    host.key_press(Key::Space);
    host.run();
    for _ in 0..2 {
        host.key_press(Key::ArrowLeft);
        host.run();
    }
    assert_eq!(host.state().current(), Some("Root"));
    assert!(!host.state().is_expanded("Root"), "collapsed parent");
    assert!(
        host.state().is_selected("First"),
        "selection survives collapse"
    );
    assert_eq!(
        host.get_by_role(Role::Tree).accesskit_node().size_of_set(),
        Some(2)
    );
    Ok(())
}

#[test]
fn invalid_projections_leave_the_current_view_intact() -> Result<(), Box<dyn Error>> {
    let mut rows = State::new(Selection::Single);
    rows.set_rows([7, 3, 5])?;
    assert_eq!(rows.set_rows([2, 2]), Err(DataError::DuplicateKey));
    assert_eq!(
        rows.set_tree([(1, 0), (2, 2)]),
        Err(DataError::MissingParent)
    );
    assert_eq!(rows.current(), Some(7));
    Ok(())
}

#[test]
fn keyboard_and_assistive_actions_reveal_rows_in_nested_scrollers() -> Result<(), Box<dyn Error>> {
    let mut rows = State::new(Selection::Single);
    rows.set_rows(0..500)?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 180.0))
        .build_ui_state(
            |ui, model| {
                ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                    ui.add_space(84.0);
                    table(ui, model);
                    ui.add_space(84.0);
                });
            },
            Model { rows, calls: 0 },
        );
    host.get_by_role_and_label(Role::Row, "Item 1")
        .click_accesskit();
    host.run();
    assert!(host.state().rows.is_selected(1), "assistive selection");
    let row = host.get_by_role_and_label(Role::Row, "Item 1");
    assert!(
        row.rect().top() >= 0.0 && row.rect().bottom() <= 160.0,
        "assistive {:?} entirely visible",
        row.rect()
    );
    host.get_by_role_and_label(Role::GridCell, "2")
        .click_accesskit();
    host.run();
    assert!(
        host.state().rows.is_selected(2),
        "assistive cell activation selects its row"
    );
    let row = host.get_by_role_and_label(Role::Row, "Item 2");
    assert!(
        row.rect().top() >= 0.0 && row.rect().bottom() <= 160.0,
        "cell {:?} entirely visible",
        row.rect()
    );
    for (key, label) in [(Key::End, "Item 499"), (Key::Home, "Item 0")] {
        host.key_press(key);
        host.run();
        let row = host.get_by_role_and_label(Role::Row, label);
        assert!(
            row.rect().top() >= 0.0 && row.rect().bottom() <= 160.0,
            "{label} {:?}",
            row.rect()
        );
    }
    Ok(())
}

#[test]
fn read_only_roles_and_large_labels_keep_their_full_names() -> Result<(), Box<dyn Error>> {
    const LONG: &str = "Ein vollständig ausgeschriebener und lokalisierter Gruppenname";
    for mode in Mode::ALL {
        let mut rows = State::new(Selection::None);
        rows.set_rows([2, 9])?;
        let mut labels = State::new(Selection::None);
        labels.set_rows([LONG])?;
        let mut host = Harness::builder()
            .with_size(egui::vec2(400.0, 300.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(
                move |ui, (rows, labels)| {
                    let _palette =
                        appearance::brand(ui.style_mut(), mode, Density::Touch, Motion::Reduced);
                    ui.style_mut().override_font_id = Some(egui::FontId::proportional(28.0));
                    let columns = [Column::new("Label"), Column::new("Count").numeric()];
                    Collection::table(Id::unique("values"), "Values", &columns)
                        .max_height(190.0)
                        .show(ui, rows, |key, column| {
                            if column == 0 {
                                LONG.to_owned()
                            } else {
                                key.to_string()
                            }
                        });
                    ui.add_enabled_ui(false, |ui| {
                        Collection::list(Id::unique("descriptions"), "Descriptions")
                            .max_height(88.0)
                            .show(ui, labels, |key, _| key);
                    });
                },
                (rows, labels),
            );
        assert_eq!(
            host.get_by_role(Role::Table)
                .accesskit_node()
                .data()
                .column_count(),
            Some(2)
        );
        let cell = host.get_by_role_and_label(Role::Cell, "2");
        assert_eq!(cell.accesskit_node().is_selected(), None);
        assert!(cell.rect().height() >= 48.0, "{mode:?} touch height");
        let other = host.get_by_role_and_label(Role::Cell, "9");
        assert!(
            other.rect().top() - cell.rect().bottom() >= 11.99,
            "{mode:?} touch gap {:?}, {:?}",
            cell.rect(),
            other.rect()
        );
        assert!(
            host.output().shapes.iter().any(|clip| matches!(&clip.shape,
            egui::Shape::Text(text) if text.galley.elided && text.galley.text() == LONG)),
            "{mode:?} ellipsis"
        );
        let list = host.get_by_role(Role::List);
        assert_eq!(list.accesskit_node().size_of_set(), Some(1));
        let item = host.get_by_role_and_label(Role::ListItem, LONG);
        assert!(
            item.accesskit_node().is_disabled(),
            "{mode:?} disabled item"
        );
        item.click_accesskit();
        host.run();
        assert_eq!(host.state().1.selected().count(), 0);
    }
    Ok(())
}

#[test]
fn headers_are_keyboard_operable_and_opening_uses_object_keys() -> Result<(), Box<dyn Error>> {
    let mut rows = State::new(Selection::Single);
    rows.set_rows([7, 3, 9])?;
    let mut host =
        Harness::builder().build_ui_state(
            |ui, (rows, opened)| {
                let columns = [Column::new("Key").sortable("Key up", "Key down")];
                let outcome = Collection::table(Id::unique("catalogue"), "Catalogue", &columns)
                    .show(ui, rows, |key, _| key.to_string());
                if let Some(sort) = outcome.sort {
                    rows.sort_by(sort, Ord::cmp);
                }
                if let Some(key) = outcome.opened {
                    *opened = Some(key);
                }
            },
            (rows, None),
        );
    for key in [Key::Tab, Key::ArrowUp, Key::Enter] {
        host.key_press(key);
        host.run();
    }
    assert!(
        host.get_by_role_and_label(Role::ColumnHeader, "Key up")
            .is_focused(),
        "sortable heading active"
    );
    for key in [Key::ArrowDown, Key::Home, Key::Enter] {
        host.key_press(key);
        host.run();
    }
    assert_eq!(host.state().1, Some(3));
    Ok(())
}
