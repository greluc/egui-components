//! Surface, selection and primary interaction contrast.

use flieder_design::{Mode, Palette, Rgb};

#[test]
fn foregrounds_survive_every_workspace_layer() {
    for mode in Mode::ALL {
        let p = Palette::brand(mode);
        let w = p.workspace();
        let minimum = mode.text_minimum();
        for surface in [p.canvas, w.header, p.panel, p.control, p.selection, w.plot] {
            for ink in [p.text, p.secondary, p.accent, p.error, p.warning, p.success] {
                assert!(
                    ink.contrast(surface) >= minimum,
                    "{mode:?} {ink:?} / {surface:?}"
                );
            }
            for edge in [p.border, w.marker, w.primary_edge, w.primary_hover_edge] {
                assert!(
                    edge.contrast(surface) >= 3.0,
                    "{mode:?} {edge:?} / {surface:?}"
                );
            }
        }
        for state in [p.accent_fill, w.primary_hover, w.primary_pressed] {
            assert!(p.on_accent.contrast(state) >= minimum, "{mode:?} {state:?}");
        }
    }
}

#[test]
fn custom_surfaces_keep_their_own_primary_and_marker() {
    for mode in Mode::ALL {
        let p = Palette::new(mode, Rgb::TEAL);
        let w = p.workspace();
        assert_eq!(w.marker, p.accent, "personal selection");
        assert_eq!(w.primary_hover, p.accent_fill, "personal fill");
        assert_eq!(w.header, p.panel, "personal layers");
    }
}
