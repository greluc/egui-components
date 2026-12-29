//! Control metrics are measured before toolkit scaling.

use flieder_design::{ControlRole, Density};

#[test]
fn the_visible_shape_may_be_smaller_than_its_target() {
    use ControlRole::{Action, NumericSegment, Search, TableRow, TextSegment, Toolbar};

    for (density, large, small, label, gap, target) in [
        (Density::Compact, 32.0, 28.0, 13.0, 6.0, 28.0),
        (Density::Comfortable, 36.0, 32.0, 14.0, 8.0, 36.0),
        (Density::Touch, 48.0, 48.0, 16.0, 12.0, 48.0),
    ] {
        for (role, visual) in [
            (Action, large),
            (Toolbar, small),
            (TextSegment, small),
            (NumericSegment, small),
            (Search, large),
            (TableRow, small),
        ] {
            let size = density.size(role);
            assert_eq!(
                [size.visual, size.target, size.label, size.gap],
                [visual, f32::max(visual, target), label, gap],
                "{role:?} at {density:?}"
            );
        }
    }
}
