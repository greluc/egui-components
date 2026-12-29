//! A host index supplies keys and reverse lookups for the visible window.
use egui::accesskit::Role;
use egui::{Id, Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::collections::{Collection, Column, Selection, State};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Host {
    rows: State<usize>,
    texts: usize,
    menu: Option<usize>,
}

fn install(rows: &mut State<usize>, first: usize, count: usize, reads: &Arc<AtomicUsize>) {
    let reads = Arc::clone(reads);
    rows.set_indexed(
        count,
        move |index| {
            reads.fetch_add(1, Ordering::Relaxed);
            first + index
        },
        move |key| key.checked_sub(first),
        None,
    );
}

#[test]
fn active_column_and_context_follow_the_key() {
    let reads = Arc::new(AtomicUsize::new(0));
    let mut rows = State::new(Selection::Single);
    install(&mut rows, 0, 1_000_000, &reads);
    assert!(rows.focus(99), "initial focus");
    let mut host = Harness::builder()
        .with_size(egui::vec2(400.0, 300.0))
        .build_ui_state(
            |ui, state: &mut Host| {
                let columns = [Column::new("Label"), Column::new("Value")];
                state.texts = 0;
                let result = Collection::table(Id::unique("items"), "Items", &columns)
                    .cell_navigation()
                    .with_menu()
                    .max_height(190.0)
                    .show_external(
                        ui,
                        &mut state.rows,
                        |_| false,
                        |key, column| {
                            state.texts += 1;
                            format!("{key}-{column}")
                        },
                    );
                if let Some(menu) = result.menu {
                    state.menu = Some(menu.key);
                }
            },
            Host {
                rows,
                texts: 0,
                menu: None,
            },
        );
    host.key_press(Key::Tab);
    host.run();
    host.key_press(Key::ArrowRight);
    host.run();
    install(&mut host.state_mut().rows, 97, 10, &reads);
    host.run();
    let cell = host.get_by_role_and_label(Role::GridCell, "99-1");
    assert!(cell.is_focused(), "column preserved");
    assert_eq!(
        cell.accesskit_node().data().row_index(),
        Some(2),
        "filtered position"
    );
    host.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    host.run();
    assert_eq!(host.state().menu, Some(99), "correct object");
    host.state_mut()
        .rows
        .set_indexed(100, |i| 99 - i, |k| 99usize.checked_sub(k), None);
    host.run();
    assert_eq!(
        host.get_by_role_and_label(Role::GridCell, "99-1")
            .accesskit_node()
            .data()
            .row_index(),
        Some(0),
        "sorted position"
    );
    assert!(
        reads.load(Ordering::Relaxed) < 500 && host.state().texts < 50,
        "bounded reads"
    );
}
