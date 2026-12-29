//! A synthetic ordered host snapshot with independently counted lookup costs.
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use egui::Id;
use egui_kittest::Harness;
use flieder_egui::collections::{Collection, Column, Selection, State};

#[test]
fn indexed_table_costs_are_separate_from_host_storage() -> Result<(), &'static str> {
    const ROWS: usize = 1_000_000;
    let keys: Arc<[usize]> = (0..ROWS).map(|key| key * 2).collect();
    let forward = Arc::new(AtomicUsize::new(0));
    let reverse = Arc::new(AtomicUsize::new(0));
    let mut rows = State::new(Selection::Multiple);
    let positions = Arc::clone(&keys);
    let reads = Arc::clone(&forward);
    let comparisons = Arc::clone(&reverse);
    rows.set_indexed(
        ROWS,
        move |i| {
            reads.fetch_add(1, Ordering::Relaxed);
            assert!(i < ROWS, "index within snapshot");
            i * 2
        },
        move |key| {
            positions
                .binary_search_by(|probe| {
                    comparisons.fetch_add(1, Ordering::Relaxed);
                    probe.cmp(&key)
                })
                .ok()
        },
        None,
    );
    let mut probes = 0;
    let first = keys.partition_point(|key| {
        probes += 1;
        *key < 1_999_900
    });
    let selected = *keys.get(first).ok_or("missing prefix")?;
    assert!(rows.focus(selected), "seek by key");
    rows.set_selected(selected, true);
    let mut host = Harness::builder()
        .with_size(egui::vec2(640.0, 400.0))
        .build_ui_state(
            |ui, state: &mut (State<usize>, usize)| {
                state.1 = 0;
                let columns = [Column::new("Index"), Column::new("Value")];
                let _result = Collection::table(Id::unique("table"), "Objects", &columns)
                    .max_height(240.0)
                    .show(ui, &mut state.0, |key, _| {
                        state.1 += 1;
                        key.to_string()
                    });
            },
            (rows, 0),
        );
    host.run();
    let (state, cells) = host.state();
    let reads = forward.load(Ordering::Relaxed);
    let comparisons = reverse.load(Ordering::Relaxed);
    let bytes = size_of_val(keys.as_ref());
    assert_eq!(bytes, ROWS * size_of::<usize>(), "separate host index");
    assert!(size_of_val(state) < bytes / 1000, "inline state");
    assert!(state.is_selected(selected), "selection");
    assert!(
        (1..80).contains(cells) && reads < 500 && comparisons < 500 && probes <= 21,
        "cells {cells}, reads {reads}, reverse {comparisons}, prefix {probes}"
    );
    Ok(())
}
