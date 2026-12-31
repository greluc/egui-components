use egui::accesskit::Role;
use egui::{Key, Rect, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::Density;
use flieder_egui::design::Mode;

use super::{FIRST, LAST, MENU, SECOND, State, THIRD};

fn visible_caption(host: &Harness<'_, State>, title: &str) -> Option<String> {
    let tab = host.get_by_role_and_label(Role::Tab, title).rect();
    let viewport = host.get_by_role(Role::TabList).rect();
    let visible = tab.intersect(viewport);
    host.output().shapes.iter().find_map(|clip| {
        if let Shape::Text(text) = &clip.shape
            && text.galley.text() == title
        {
            let ink = text.visual_bounding_rect();
            let available = visible.intersect(clip.clip_rect);
            if available.intersects(ink) {
                assert!(
                    available
                        .expand(0.5 / host.output().pixels_per_point)
                        .contains_rect(ink),
                    "{title} painted at {ink:?} across {available:?}"
                );
                return text.galley.rows.first().map(|row| row.text());
            }
        }
        None
    })
}

fn edge(host: &Harness<'_, State>, title: &str) -> Rect {
    let tab = host.get_by_role_and_label(Role::Tab, title).rect();
    let visible = tab.intersect(host.get_by_role(Role::TabList).rect());
    assert!(
        visible.is_positive() && visible.width() < tab.width(),
        "{title} at {visible:?}"
    );
    let caption = visible_caption(host, title);
    assert!(
        caption.is_some_and(|text| text.ends_with('…') && text != "…"),
        "a readable prefix for {title}"
    );
    visible
}

#[test]
fn a_partial_title_shows_a_complete_prefix_and_offers_the_full_title() {
    let mut host = super::window(Mode::Dark, Density::Comfortable, 1.0, 14.0);
    host.state_mut().width = 380.0;
    host.run();
    let second = host.get_by_label(SECOND).rect();
    let viewport = host.get_by_role(Role::TabList).rect();
    host.state_mut().width -= viewport.right() - second.left() - 42.0;
    host.run();
    let menu = host.get_by_label(MENU).rect();
    let visible = edge(&host, SECOND);
    host.event(egui::Event::PointerMoved(visible.center()));
    host.ctx
        .global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
    host.run();
    assert!(
        host.get_by_role(Role::Tooltip)
            .query_by_value(SECOND)
            .is_some(),
        "full tooltip"
    );
    host.event(egui::Event::PointerGone);
    for (key, title) in [
        (Key::F6, FIRST),
        (Key::ArrowRight, SECOND),
        (Key::End, LAST),
    ] {
        host.key_press(key);
        host.run();
        super::check_targets(&host, title, Density::Comfortable, 1.0);
        assert!(host.get_by_label(title).is_focused(), "focus on {title}");
        assert_eq!(host.get_by_label(MENU).rect(), menu, "fixed menu");
    }
}

#[test]
fn no_glyph_straddles_either_end_of_the_panel_strip() {
    for mode in Mode::ALL {
        for (scale, density) in [
            (0.8, Density::Comfortable),
            (1.5, Density::Compact),
            (2.0, Density::Touch),
        ] {
            let mut host = super::window(mode, density, scale, 14.0);
            for width in [180.0, 201.25, 242.0, 296.5, 340.0] {
                host.state_mut().width = width;
                for selected in [11, 37] {
                    host.state_mut().selected = selected;
                    host.run();
                    for title in [FIRST, SECOND, THIRD, LAST] {
                        let _caption = visible_caption(&host, title);
                    }
                }
            }
        }
    }
}
