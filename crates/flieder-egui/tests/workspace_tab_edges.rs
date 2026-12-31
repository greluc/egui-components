//! Both edges of a horizontally scrolled workspace bar.

use egui::accesskit::Role;
use egui::{Id, Key, Modifiers, MouseWheelSource, MouseWheelUnit, Rect, Shape, TouchPhase};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flieder_egui::design::Mode;
use flieder_egui::navigation::{Bar, Event, Item};
use flieder_egui::{Density, Motion, appearance};

const SELECTED: u8 = 7;
const VISIBLE: f32 = 40.0;

fn window(left: &'static str, right: &'static str, scale: f32) -> Harness<'static, u8> {
    let items = [
        Item::tab(1, "Browse"),
        Item::tab(2, "Compare"),
        Item::tab(3, "Query"),
        Item::tab(4, left),
        Item::tab(5, "Tags"),
        Item::tab(6, "Search"),
        Item::tab(SELECTED, "Objects"),
        Item::tab(8, "Sounds"),
        Item::tab(9, right),
        Item::tab(10, "Windows"),
    ];
    #[cfg(feature = "icons")]
    let items: Vec<_> = {
        use flieder_egui::icons::Icon;

        let icons = [
            Icon::Browse,
            Icon::Compare,
            Icon::Query,
            Icon::Language,
            Icon::Tags,
            Icon::Search,
            Icon::Object,
            Icon::Sound,
            Icon::Person,
            Icon::NewWindow,
        ];
        items
            .into_iter()
            .zip(icons)
            .map(|(item, icon)| item.icon(icon))
            .collect()
    };
    Harness::builder()
        .with_size([640.0, 400.0])
        .with_pixels_per_point(scale)
        .build_ui_state(
            move |ui, selected| {
                let _palette = appearance::brand(
                    ui.style_mut(),
                    Mode::Dark,
                    Density::Compact,
                    Motion::Reduced,
                );
                ui.set_width(if cfg!(feature = "icons") {
                    548.0
                } else {
                    320.0
                });
                let bar = Bar::new(Id::unique("views"), "Views", &items);
                if let Some(Event::Select(next)) = bar.tabs(ui, *selected) {
                    *selected = next;
                }
            },
            SELECTED,
        )
}

fn wheel(host: &mut Harness<'_, u8>, delta: f32) {
    let centre = host.get_by_role(Role::TabList).rect().center();
    host.event(egui::Event::PointerMoved(centre));
    host.event(egui::Event::MouseWheel {
        source: MouseWheelSource::Unknown,
        unit: MouseWheelUnit::Point,
        delta: egui::vec2(delta, 0.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    host.run();
    assert_eq!(*host.state(), SELECTED, "wheel preserves selection");
}

fn check_edge(host: &mut Harness<'_, u8>, title: &str) {
    let group = host.get_by_role_and_label(Role::TabList, "Views");
    let tab = group.get_by_role_and_label(Role::Tab, title).rect();
    let visible = group.rect().intersect(tab);
    assert!(
        (visible.width() - VISIBLE).abs() <= 1.0,
        "{title} at {visible:?}"
    );
    assert!(
        group
            .rect()
            .contains_rect(group.get_by_label("Objects").rect()),
        "selected tab"
    );
    check_content(host, title, visible);
    host.ctx
        .global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
    host.event(egui::Event::PointerMoved(visible.center()));
    host.run();
    assert!(
        host.get_by_role(Role::Tooltip)
            .query_by_value(title)
            .is_some(),
        "tooltip for {title}"
    );
    host.event(egui::Event::PointerGone);
    host.run();
}

fn check_content(host: &Harness<'_, u8>, title: &str, visible: Rect) {
    let available = visible.expand(0.5 / host.output().pixels_per_point);
    let mut caption = None;
    for clip in &host.output().shapes {
        if let Shape::Text(text) = &clip.shape
            && text.galley.text() == title
        {
            let ink = text.visual_bounding_rect();
            assert!(
                available.contains_rect(ink),
                "{title} at {ink:?} crosses {visible:?}"
            );
            caption = text.galley.rows.first().map(|row| row.text());
        }
    }
    #[cfg(feature = "icons")]
    {
        assert!(caption.is_none(), "compact symbol for {title}");
        assert!(
            host.output().shapes.iter().any(|clip| {
                matches!(&clip.shape, Shape::Rect(image) if image.brush.is_some()
                && image.rect.size() == egui::Vec2::splat(20.0)
                && available.contains_rect(image.rect)
                && (visible.center().x - image.rect.center().x).abs() <= 0.5)
            }),
            "centred symbol for {title}"
        );
    }
    #[cfg(not(feature = "icons"))]
    assert!(
        caption.is_some_and(|text| text.ends_with('…') && text != "…"),
        "prefix for {title}"
    );
}

#[test]
fn the_visible_ends_keep_whole_content_and_full_accessible_titles() {
    for scale in [1.0, 1.5] {
        for (left, right) in [
            ("Localisation", "Characters"),
            ("Lokalisierung", "Charaktere"),
        ] {
            let mut host = window(left, right, scale);
            let viewport = host.get_by_role(Role::TabList).rect();
            let delta = viewport.left() + VISIBLE - host.get_by_label(left).rect().right();
            wheel(&mut host, delta);
            check_edge(&mut host, left);
            let delta = viewport.right() - VISIBLE - host.get_by_label(right).rect().left();
            wheel(&mut host, delta);
            check_edge(&mut host, right);
            host.get_by_label("Objects").focus();
            host.run();
            for (key, title) in [(Key::End, "Windows"), (Key::Home, "Browse")] {
                host.key_press(key);
                host.run();
                let tab = host.get_by_role_and_label(Role::Tab, title);
                assert!(
                    tab.is_focused() && viewport.contains_rect(tab.rect()),
                    "reveal {title}"
                );
            }
        }
    }
}
