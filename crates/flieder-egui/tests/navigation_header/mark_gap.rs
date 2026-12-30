use egui::load::SizedTexture;
use egui::{Rect, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::Mode;
use flieder_egui::workspace::NavigationHeader;
use flieder_egui::{Density, Motion, appearance};

use super::MARK;

const SCALES: [f32; 3] = [1.0, 1.5, 2.0];
const MARK_WIDTH: f32 = 32.0;
const MARK_GAP: f32 = 8.0;
const DENSITIES: [Density; 3] = [Density::Compact, Density::Comfortable, Density::Touch];

fn header(
    density: Density,
    scale: f32,
    identity: NavigationHeader<'static>,
) -> Harness<'static, u8> {
    Harness::builder()
        .with_size([2560.0, 1080.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            move |ui, key| {
                let _palette =
                    appearance::brand(ui.style_mut(), Mode::Dark, density, Motion::Reduced);
                super::show(ui, key, identity);
            },
            1,
        )
}

fn artwork(host: &Harness<'_, u8>) -> Option<Rect> {
    host.output().shapes.iter().find_map(|clip| {
        let Shape::Rect(image) = &clip.shape else {
            return None;
        };
        (image.fill_texture_id() == MARK).then_some(image.rect)
    })
}

fn control_spacing(host: &Harness<'_, u8>) -> f32 {
    host.get_by_label("Speichern").rect().left() - host.get_by_label("Lokal").rect().right()
}

fn check_gap(host: &Harness<'_, u8>, gap: f32, command_gap: f32) {
    let mark = artwork(host).unwrap_or(Rect::NOTHING);
    let title = host.get_by_label("Studio").rect();
    let actual = title.left() - mark.right();
    assert!(
        (actual - gap).abs() < 0.01,
        "mark gap {actual} instead of {gap}"
    );
    assert!(
        (control_spacing(host) - command_gap).abs() < 0.01,
        "expected command gap {command_gap}"
    );
}

#[test]
fn the_mark_gap_is_independent_of_control_spacing() {
    for density in DENSITIES {
        for scale in SCALES {
            let plain = NavigationHeader::new("Studio", "Lokal");
            let marked = plain.mark(SizedTexture::new(MARK, [MARK_WIDTH; 2]));
            let default = header(density, scale, marked);
            let gap = control_spacing(&default);
            check_gap(&default, gap, gap);
            let fixed = header(density, scale, marked.mark_gap(MARK_GAP));
            check_gap(&fixed, MARK_GAP, gap);
        }
    }
}

fn single_row_at(host: &mut Harness<'_, u8>, width: f32) -> bool {
    host.set_size(egui::vec2(width, 1080.0)).run();
    let tab = host.get_by_label("Dokumente durchsuchen");
    let command = host.get_by_label("Speichern");
    command.rect().y_range().contains(tab.rect().center().y)
}

fn first_single_row_width(host: &mut Harness<'_, u8>) -> f32 {
    let (mut below, mut above) = (320_u16, 1280_u16);
    while above - below > 1 {
        let width = below.midpoint(above);
        if single_row_at(host, f32::from(width)) {
            above = width;
        } else {
            below = width;
        }
    }
    f32::from(above)
}

#[test]
fn only_visible_artwork_and_its_gap_shift_the_wrap_point() {
    for density in DENSITIES {
        for scale in SCALES {
            let plain = NavigationHeader::new("Studio", "Lokal");
            let mut reference = header(density, scale, plain);
            let spacing = control_spacing(&reference);
            let baseline = first_single_row_width(&mut reference);
            let custom = plain.mark_gap(MARK_GAP);
            let mut unmarked = header(density, scale, custom);
            assert!(single_row_at(&mut unmarked, baseline), "no phantom gap");
            assert!(artwork(&unmarked).is_none(), "no mark supplied");
            let marked = custom.mark(SizedTexture::new(MARK, [MARK_WIDTH; 2]));
            let mut host = header(density, scale, marked);
            host.get_by_label("Dokumente durchsuchen").focus();
            let threshold = baseline + MARK_WIDTH + MARK_GAP;
            for (width, fits) in [(threshold, true), (threshold - 1.0, false)] {
                assert_eq!(
                    single_row_at(&mut host, width),
                    fits,
                    "{density:?} {scale}× at {width}"
                );
                check_gap(&host, MARK_GAP, spacing);
                assert!(
                    host.get_by_label("Dokumente durchsuchen").is_focused(),
                    "stable tab focus"
                );
            }
        }
    }
}

#[test]
fn an_unusable_mark_gap_falls_back_to_spacing_or_hides_the_mark_if_too_wide() {
    let plain = NavigationHeader::new("Studio", "Lokal");
    let marked = plain.mark(SizedTexture::new(MARK, [MARK_WIDTH; 2]));
    let render = |identity| header(Density::Touch, 1.0, identity);
    let reference = render(plain);
    let spacing = control_spacing(&reference);
    check_gap(&render(marked.mark_gap(0.0)), 0.0, spacing);
    for gap in [f32::NAN, f32::INFINITY, -1.0] {
        check_gap(
            &render(marked.mark_gap(MARK_GAP).mark_gap(gap)),
            spacing,
            spacing,
        );
    }
    let hidden = render(marked.mark_gap(2560.0));
    assert!(artwork(&hidden).is_none(), "no room for both mark and gap");
    for label in ["Studio", "Dokumente durchsuchen", "Lokal", "Speichern"] {
        assert_eq!(
            hidden.get_by_label(label).rect(),
            reference.get_by_label(label).rect(),
            "{label}"
        );
    }
}
