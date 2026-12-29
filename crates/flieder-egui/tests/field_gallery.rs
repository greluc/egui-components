//! Read-only field samples use the same paint as interactive controls.
use egui::accesskit::{Role, Toggled};
use egui::epaint::ClippedShape;
use egui::{Id, Key, Rect, Shape, StrokeKind, Ui};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use flieder_egui::design::{Mode, Palette, Rgb};
use flieder_egui::inputs::{self, Choice, Choices, Scale, Setting, ShortcutField, Slider};
use flieder_egui::segmented::PreviewState;
use flieder_egui::{Density, Field, Motion, ViewTheme};

const FIELDS: [(Role, &str); 8] = [
    (Role::CheckBox, "Grid"),
    (Role::Switch, "Labels"),
    (Role::RadioButton, "Lines"),
    (Role::RadioButton, "Curves"),
    (Role::ComboBox, "View"),
    (Role::Slider, "Zoom"),
    (Role::Button, "Binding"),
    (Role::SearchInput, "Search"),
];

fn crop(shapes: &[ClippedShape], rect: Rect) -> impl Iterator<Item = &ClippedShape> {
    shapes
        .iter()
        .filter(move |s| s.shape.visual_bounding_rect().intersects(rect))
}

fn controls(ui: &mut Ui, scale: Scale) {
    assert_eq!(
        Setting::new(Id::unique("grid"), "Grid").check(ui, Toggled::True),
        None,
        "check"
    );
    assert_eq!(
        Setting::new(Id::unique("labels"), "Labels").switch(ui, true),
        None,
        "switch"
    );
    let mut query = String::new();
    assert!(
        Field::search_with_results(
            ui,
            Id::unique("search"),
            "Search",
            &mut query,
            "Clear",
            "None"
        )
        .is_none(),
        "no search event"
    );
    let items = [Choice::new(0, "Lines"), Choice::new(1, "Other")];
    let group = Choices::new(Id::unique("type"), "Type", &items);
    assert_eq!(group.radio(ui, 0), None, "radio");
    let wrapped = [Choice::new(0, "Curves")];
    let row = Choices::new(Id::unique("layout"), "Layout", &wrapped);
    assert_eq!(row.radio_wrapped(ui, 0), None, "wrap");
    assert_eq!(
        Choices::new(Id::unique("view"), "View", &items).combo(ui, 0),
        None,
        "combo"
    );
    assert_eq!(
        Slider::new(Id::unique("zoom"), "Zoom", scale).show(ui, 0.5, |_| "50 %".into()),
        None,
        "slider"
    );
    assert_eq!(
        ShortcutField::new(Id::unique("keys"), "Binding", "Record").show(ui, "F8", Ok::<_, ()>),
        None,
        "shortcut"
    );
}

const fn system_palette() -> Palette {
    let mut system = Palette::brand(Mode::DarkContrast);
    system.control = system.canvas;
    system.accent = system.text;
    system.border = Rgb::new(204, 192, 226);
    system
}

#[test]
fn gallery_paints_each_state_without_taking_focus() -> Result<(), Box<dyn std::error::Error>> {
    let scale = Scale::try_new(0.0..=1.0, 0.1)?;
    for palette in Mode::ALL
        .into_iter()
        .map(Palette::brand)
        .chain([system_palette()])
    {
        let builder = Harness::builder()
            .with_size(egui::vec2(460.0, 1100.0))
            .with_pixels_per_point(1.5);
        #[cfg(feature = "noto-sans")]
        let builder = builder.with_context_setup(|ctx| {
            let mut fonts = egui::FontDefinitions::default();
            flieder_egui::typography::install(&mut fonts);
            ctx.set_fonts(fonts);
        });
        let mut host = builder.build_ui_state(
            move |ui, state: &mut PreviewState| {
                let _first = ui.button("First");
                ViewTheme::new(palette, Density::Touch, Motion::Reduced).scope(
                    ui,
                    Id::unique("gallery"),
                    |ui| {
                        inputs::preview(ui, *state, |ui| controls(ui, scale));
                    },
                );
                let _last = ui.button("Last");
            },
            PreviewState::Rest,
        );
        host.key_press(Key::Tab);
        host.run();
        let rest = host.output().shapes.clone();
        let values = |host: &Harness<'_, PreviewState>| {
            FIELDS.map(|(role, label)| {
                let field = host.get_by_role_and_label(role, label);
                let node = field.accesskit_node();
                (
                    field.rect(),
                    node.value(),
                    node.toggled(),
                    node.numeric_value(),
                )
            })
        };
        let initial = values(&host);
        for state in [
            PreviewState::Hovered,
            PreviewState::Pressed,
            PreviewState::Focused,
            PreviewState::Disabled,
        ] {
            *host.state_mut() = state;
            host.run();
            assert!(
                host.get_by_label("First").is_focused(),
                "gallery never takes focus"
            );
            assert_eq!(values(&host), initial, "same tree and layout");
            for (role, label) in FIELDS {
                let field = host.get_by_role_and_label(role, label);
                let area = field.rect().expand(4.0);
                if role == Role::SearchInput {
                    assert!(
                        crop(&host.output().shapes, field.rect())
                            .any(|s| matches!(s.shape, Shape::Circle(_))),
                        "search lens"
                    );
                }
                if state == PreviewState::Disabled {
                    continue;
                }

                assert!(
                    crop(&rest, area).ne(crop(&host.output().shapes, area)),
                    "{state:?} {label}"
                );
                assert!(field.accesskit_node().is_disabled(), "inert");
            }
        }
        host.get_by_label("Labels").click_accesskit();
        host.run();
        host.key_press(Key::Tab);
        host.run();
        assert!(host.get_by_label("Last").is_focused(), "no extra stop");
    }
    Ok(())
}

#[test]
fn pointer_and_focus_outlines_coexist() {
    let mut host = Harness::new_ui(|ui| {
        ViewTheme::new(system_palette(), Density::Touch, Motion::Reduced).scope(
            ui,
            Id::unique("host"),
            |ui| {
                let _change = Setting::new(Id::unique("setting"), "Grid").check(ui, Toggled::False);
            },
        );
    });
    host.key_press(Key::Tab);
    host.run();
    host.get_by_label("Grid").hover();
    host.run();
    let node = host.get_by_label("Grid");
    assert!(node.is_focused(), "still focused");
    for kind in [StrokeKind::Inside, StrokeKind::Outside] {
        let outlined = host.output().shapes.iter().any(|shape| {
            matches!(&shape.shape, Shape::Rect(r)
                if r.rect == node.rect() && r.stroke_kind == kind && r.stroke.width > 0.0)
        });
        assert!(outlined, "{kind:?}");
    }
}

#[test]
fn simultaneous_examples_match_a_live_hover() -> Result<(), Box<dyn std::error::Error>> {
    let scale = Scale::try_new(0.0..=1.0, 0.1)?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(460.0, 1024.0))
        .build_ui_state(
            move |ui, live: &mut bool| {
                ViewTheme::new(system_palette(), Density::Touch, Motion::Reduced).scope(
                    ui,
                    Id::unique("theme"),
                    |ui| {
                        if *live {
                            controls(ui, scale);
                        } else {
                            inputs::preview(ui, PreviewState::Hovered, |ui| controls(ui, scale));
                        }
                        for (index, state) in [PreviewState::Pressed, PreviewState::Focused]
                            .into_iter()
                            .enumerate()
                        {
                            inputs::preview(ui, state, |ui| {
                                let _sample =
                                    Setting::new(Id::unique(("sample", index)), "Example")
                                        .switch(ui, false);
                            });
                        }
                    },
                );
            },
            false,
        );
    let sample = host.output().shapes.clone();
    let other = host
        .get_by_role_and_label(Role::RadioButton, "Other")
        .rect()
        .shrink(0.5);
    *host.state_mut() = true;
    host.run();

    assert!(
        crop(&sample, other).eq(crop(&host.output().shapes, other)),
        "unselected radio stays at rest"
    );
    for (role, label) in FIELDS {
        let target = host.get_by_role_and_label(role, label);
        let rect = target.rect().shrink(0.5);
        target.hover();
        host.run();

        assert!(
            crop(&sample, rect).eq(crop(&host.output().shapes, rect)),
            "same hover paint for {label}"
        );
    }
    Ok(())
}

#[test]
fn framed_fields_paint_one_system_highlight() -> Result<(), Box<dyn std::error::Error>> {
    let scale = Scale::try_new(0.0..=1.0, 0.1)?;
    let mut host = Harness::builder()
        .with_size(egui::vec2(460.0, 1100.0))
        .build_ui(move |ui| {
            ViewTheme::new(system_palette(), Density::Touch, Motion::Reduced).scope(
                ui,
                Id::unique("live"),
                |ui| controls(ui, scale),
            );
        });
    let colour = flieder_egui::appearance::colour(system_palette().accent);
    for role in [Role::Button, Role::SearchInput, Role::ComboBox] {
        let field = host.get_by_role(role);
        let rect = field.rect().shrink(1.0);
        field.hover();
        host.run();
        let count = crop(&host.output().shapes, rect)
            .filter(|shape| {
                matches!(&shape.shape, Shape::Rect(r)
                    if r.stroke.color == colour && r.stroke.width > 0.0)
            })
            .count();
        assert_eq!(count, 1, "{role:?} has one outline");
    }
    Ok(())
}
