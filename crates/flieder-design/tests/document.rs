//! Public print roles for native and portable publication layouts.

use flieder_design::document::{Heading, SHEET_TITLE, TABLE};
use flieder_design::{Mode, Palette, Rgb};

#[test]
fn calibrated_sheet_title_keeps_the_full_drawing_area() {
    assert_eq!((SHEET_TITLE.size_pt, SHEET_TITLE.line_height_pt), (20, 30));
    assert_eq!((SHEET_TITLE.gap_mm, SHEET_TITLE.reserved_mm), (3, 14));
    let height = SHEET_TITLE.height_mm();
    assert!((height - 13.583_333_333).abs() < 1e-8);
    assert!(height <= f64::from(SHEET_TITLE.reserved_mm));
    let normal = SHEET_TITLE.line_height_pt + Heading::Title.spacing().after;
    assert!(f64::from(normal) * 25.4 / 72.0 > f64::from(SHEET_TITLE.reserved_mm));
}

#[test]
fn print_spacing_is_independent_of_screen_and_page_geometry() {
    for (heading, before, after) in [
        (Heading::Title, 0, 14),
        (Heading::Contents, 24, 14),
        (Heading::H1, 24, 14),
        (Heading::H2, 20, 12),
        (Heading::H3, 16, 10),
        (Heading::H4, 14, 10),
        (Heading::H5, 14, 10),
        (Heading::H6, 14, 10),
    ] {
        let spacing = heading.spacing();
        assert_eq!(
            (spacing.before, spacing.after),
            (before, after),
            "{heading:?}"
        );
        let top = spacing.at_page_start();
        assert_eq!((top.before, top.after), (0, after));
    }
    assert_eq!((TABLE.padding_x, TABLE.padding_y), (8, 6));
    assert_eq!(TABLE.rule.to_bits(), 0.75_f32.to_bits());
    let millimetres = TABLE.rule * 25.4 / 72.0;
    assert!(millimetres >= 0.25);
}

#[test]
fn table_roles_resolve_for_each_paper_and_repeat_after_two_rows() {
    for mode in Mode::ALL {
        let palette = Palette::brand(mode);
        let table = mode.document_table();
        let (paper, stripe) = if mode.is_dark() {
            (palette.canvas, palette.panel)
        } else {
            (palette.panel, palette.canvas)
        };
        assert_eq!(table.header, Rgb::AUBERGINE);
        assert_eq!(table.heading, Rgb::LIME);
        assert_eq!(table.divider, palette.workspace().divider);
        assert_eq!(table.text, palette.text);
        assert_eq!((table.paper, table.stripe), (paper, stripe));
        assert_eq!(table.row(0), paper);
        assert_eq!(table.row(1), stripe);
        assert_eq!(table.row(2), paper);
        assert_eq!(table.row(usize::MAX), stripe);
        assert!(table.heading.contrast(table.header) >= mode.text_minimum());
        for fill in [paper, stripe] {
            assert!(table.text.contrast(fill) >= mode.text_minimum());
        }
    }
}
